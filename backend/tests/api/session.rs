//! Routes 16–18, `/api/v1/sessions`: no accounts, so the one session is `current`; sign in as a
//! saved profile or as Ana (the demo), sign out and keep the profile.

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::in_memory::Store;
use crate::support::{delete, get, memory_app, pg_app, post};

const SESSIONS: &str = "/api/v1/sessions";
const CURRENT: &str = "/api/v1/sessions/current";

#[tokio::test]
async fn a_first_visit_has_no_one_signed_in() {
    let session = get(memory_app(&Store::seeded()), CURRENT).await;
    assert_eq!(session.status, StatusCode::OK);
    let expected = json!({"signedIn": false, "user": null, "profiles": []});
    assert_eq!(session.json(), expected);
}

#[sqlx::test(migrations = false)]
async fn the_demo_signs_in_as_ana_and_starts_over_each_time(pool: PgPool) {
    let app = pg_app(&pool).await;
    let reply = post(&app, SESSIONS, json!({"demo": true})).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.headers["location"], CURRENT);
    let session = reply.json();
    assert_eq!(session["signedIn"], true);
    let user = &session["user"];
    assert_eq!(
        (&user["displayName"], &user["homeStack"]),
        (&json!("Ana"), &json!("Python / Django"))
    );
    assert_eq!(user["facts"][1]["value"], "5");
    let uri = format!("/api/v1/users/{}", user["userId"].as_str().unwrap());
    crate::support::patch(&app, &uri, json!({"name": "Changed"})).await;
    let again = post(&app, SESSIONS, json!({"demo": true})).await.json();
    assert_eq!(again["user"]["displayName"], "Ana");
    assert_eq!(again["profiles"].as_array().unwrap().len(), 1);
}

#[sqlx::test(migrations = false)]
async fn signing_out_keeps_the_profile_to_sign_back_in(pool: PgPool) {
    let app = pg_app(&pool).await;
    let created = post(&app, "/api/v1/users", json!({"name": "Sam"})).await;
    let id = created.json()["userId"].clone();
    post(&app, SESSIONS, json!({"demo": true})).await;
    for _ in 0..2 {
        let out = delete(&app, CURRENT).await;
        assert_eq!(
            (out.status, out.text.as_str()),
            (StatusCode::NO_CONTENT, "")
        );
    }
    let session = get(app.clone(), CURRENT).await.json();
    assert_eq!(
        (&session["signedIn"], &session["user"]),
        (&json!(false), &Value::Null)
    );
    let profiles = session["profiles"].as_array().unwrap();
    let names: Vec<_> = profiles.iter().map(|p| p["name"].clone()).collect();
    assert_eq!(names, [json!("Sam"), json!("Ana")]);
    let back = post(&app, SESSIONS, json!({"userId": id})).await.json();
    assert_eq!(back["user"]["displayName"], "Sam");
}

#[tokio::test]
async fn unknown_users_sessions_and_requests_are_refused() {
    let app = memory_app(&Store::seeded());
    let unknown = post(&app, SESSIONS, json!({"userId": Uuid::now_v7()})).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    let no_demo = post(&app, SESSIONS, json!({"demo": false})).await;
    assert_eq!(no_demo.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        post(&app, SESSIONS, json!({})).await.status,
        StatusCode::BAD_REQUEST
    );
    let other = "/api/v1/sessions/other";
    assert_eq!(get(app.clone(), other).await.status, StatusCode::NOT_FOUND);
    assert_eq!(delete(&app, other).await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = false)]
async fn postgres_keeps_the_newest_open_session(pool: PgPool) {
    let app = pg_app(&pool).await;
    assert_eq!(get(app.clone(), CURRENT).await.json()["signedIn"], false);
    let created = post(&app, "/api/v1/users", json!({"name": "Sam"})).await;
    let sam = created.json()["userId"].clone();
    let demo = post(&app, SESSIONS, json!({"demo": true})).await.json();
    assert_eq!(demo["user"]["facts"][1]["value"], "5");
    post(&app, SESSIONS, json!({"demo": true})).await;
    let back = post(&app, SESSIONS, json!({"userId": sam})).await.json();
    assert_eq!(back["user"]["displayName"], "Sam");
    assert_eq!(back["profiles"].as_array().unwrap().len(), 2);
    assert_eq!(delete(&app, CURRENT).await.status, StatusCode::NO_CONTENT);
    assert_eq!(get(app, CURRENT).await.json()["signedIn"], false);
}

#[sqlx::test(migrations = false)]
async fn the_demo_is_on_version_two_with_ecto_in_progress(pool: PgPool) {
    let app = pg_app(&pool).await;
    // Twice: the second sign-in starts the whole journey over.
    post(&app, SESSIONS, json!({"demo": true})).await;
    let reply = post(&app, SESSIONS, json!({"demo": true})).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.json());
    let id = reply.json()["user"]["userId"].clone();
    let ana = format!("/api/v1/users/{}", id.as_str().unwrap());
    let goals = get(app.clone(), &format!("{ana}/goals")).await.json();
    let goal = &goals["items"][0];
    assert_eq!(goal["title"], "Elixir / Phoenix");
    assert_eq!(goal["progressLabel"], "Path version 2");
    assert_eq!(goal["progressCount"], "2 of 9 steps");
    assert!(goal["nextText"].as_str().unwrap().starts_with("Next: Ecto"));
    let (ticked, unseen): (i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM skill_checklist_items i JOIN skills s ON s.id = i.skill_id
                 WHERE s.name ILIKE 'ecto%'),
                (SELECT count(*) FROM user_paths WHERE NOT is_change_seen)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (ticked, unseen),
        (1, 0),
        "one Ecto item ticked, no new change"
    );
}
