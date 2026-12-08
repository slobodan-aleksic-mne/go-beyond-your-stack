//! Routes 16–18, `/api/v1/sessions`: a browser's own session is `current`; sign in as one of its
//! profiles or as Ana (the demo), sign out and keep the profile.

mod guard;
mod ownership;
mod shared;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::api::skill_checklist_item::mark_done;
use crate::support::ana::new_user;
use crate::support::in_memory::Store;
use crate::support::{delete, get, memory_app, pg_app, post};

const SESSIONS: &str = "/api/v1/sessions";
const CURRENT: &str = "/api/v1/sessions/current";

#[tokio::test]
async fn a_first_visit_has_no_one_signed_in() {
    let session = get(memory_app(&Store::seeded()), CURRENT).await;
    assert_eq!(session.status, StatusCode::OK);
    let expected = json!({"signedIn": false, "user": null, "profiles": [], "startPage": "/start"});
    assert_eq!(session.json(), expected);
    let out = delete(&memory_app(&Store::seeded()), CURRENT).await;
    assert_eq!(out.status, StatusCode::NO_CONTENT, "nothing to end");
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
async fn the_demo_starts_over_after_a_custom_skill_joined_her_path(pool: PgPool) {
    let app = pg_app(&pool).await;
    let session = post(&app, SESSIONS, json!({"demo": true})).await.json();
    let ana = session["user"]["userId"].as_str().unwrap();
    let item = json!({"name": "Zig", "custom": true});
    let added = post(&app, format!("/api/v1/users/{ana}/gap-items"), item).await;
    assert_eq!(added.status, StatusCode::CREATED);
    let again = post(&app, SESSIONS, json!({"demo": true})).await;
    assert_eq!(again.status, StatusCode::CREATED);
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

#[sqlx::test(migrations = false)]
async fn the_demo_profile_shows_her_jobs_and_what_the_path_taught(pool: PgPool) {
    let app = pg_app(&pool).await;
    let session = post(&app, SESSIONS, json!({"demo": true})).await.json();
    let user = &session["user"];
    let ana = format!("/api/v1/users/{}", user["userId"].as_str().unwrap());
    let tagline = user["tagline"].as_str().unwrap();
    assert!(tagline.starts_with("Moving from Django to Phoenix."));
    let facts: Vec<&str> = (user["facts"].as_array().unwrap().iter())
        .map(|f| f["value"].as_str().unwrap())
        .collect();
    assert_eq!(facts[..3], ["6 years", "5", "2"]);
    let roles = get(app.clone(), &format!("{ana}/roles")).await.json();
    let jobs: Vec<&str> = (roles["items"].as_array().unwrap().iter())
        .map(|r| r["company"].as_str().unwrap())
        .collect();
    assert_eq!(jobs, ["Shopwave", "DataNest"]);
    let projects = get(app.clone(), &format!("{ana}/projects")).await.json();
    assert_eq!(projects["items"][0]["context"], "At Shopwave");
    assert_eq!(projects["stacks"], json!([]), "nothing finished yet");
    // The years her jobs give are the ones in the demo data.
    let list = async |filter: &str| {
        let url = format!("{ana}/skills?filter={filter}&sort=level");
        let view = get(app.clone(), &url).await.json();
        let groups = view["groups"].as_array().unwrap().clone();
        let rows = groups
            .into_iter()
            .flat_map(|g| g["skills"].as_array().unwrap().clone());
        let row = |s: Value| {
            (
                s["name"].as_str().unwrap().to_owned(),
                s["level"].as_u64(),
                s["years"].as_u64(),
            )
        };
        let mut rows: Vec<_> = rows.map(row).collect();
        rows.sort();
        rows
    };
    let own = |name: &str, level, years| (name.to_owned(), Some(level), Some(years));
    let experience = [
        own("Django", 4, 5),
        own("Docker", 3, 3),
        own("Git", 4, 6),
        own("PostgreSQL", 3, 5),
        own("Python", 4, 6),
    ];
    assert_eq!(list("experience").await, experience);
    let taught: Vec<String> = list("path")
        .await
        .into_iter()
        .map(|(name, ..)| name)
        .collect();
    assert_eq!(taught, ["Elixir syntax", "Mix & Hex"]);
    assert_eq!(list("all").await.len(), 7);
    let view = get(app, &format!("{ana}/skills?filter=path")).await.json();
    assert_eq!(view["filters"][2]["label"], "Learned on path");
    let row = &view["groups"][0]["skills"][0];
    assert_eq!(
        (&row["source"], &row["removable"]),
        (&json!("path"), &json!(false))
    );
    assert_eq!(
        (&row["years"], &row["yearsEditable"]),
        (&Value::Null, &json!(false))
    );
}

#[sqlx::test(migrations = false)]
async fn what_ana_finished_is_not_missing_for_her_next_goal(pool: PgPool) {
    let app = pg_app(&pool).await;
    let session = post(&app, SESSIONS, json!({"demo": true})).await.json();
    let id = session["user"]["userId"].as_str().unwrap();
    let ana = format!("/api/v1/users/{id}");
    let role = json!({"type": "role", "roleId": "Frontend Engineer", "stackId": "elixir"});
    post(&app, format!("{ana}/goals"), role).await;
    let gap = get(app, &format!("{ana}/gap-items")).await.json();
    assert_eq!(gap["action"], "generate", "no path for it yet");
    let first = gap["missing"]["items"][0]["name"].as_str().unwrap();
    assert!(first.starts_with("Ecto"), "{first}");
}

#[sqlx::test(migrations = false)]
async fn the_app_opens_on_progress_in_the_middle_of_a_path(pool: PgPool) {
    let app = pg_app(&pool).await;
    let start_page = async || get(app.clone(), CURRENT).await.json()["startPage"].clone();
    let user = new_user(&app, "Mia").await;
    assert_eq!(start_page().await, "/profile", "no goal yet");
    let goal = json!({"type": "stack", "stackId": "go-lang"});
    post(&app, format!("{user}/goals"), goal).await;
    assert_eq!(start_page().await, "/profile", "no path yet");
    let path = post(&app, format!("{user}/paths"), json!({})).await.json();
    assert_eq!(start_page().await, "/progress");
    let steps = path["timeline"].as_array().unwrap().iter();
    for step in steps.filter(|i| i["isStep"] == true) {
        let id = step["id"].as_str().unwrap();
        assert_eq!(mark_done(&app, &user, id).await, StatusCode::CREATED);
    }
    assert_eq!(start_page().await, "/profile", "the goal is finished");
    let other = json!({"type": "stack", "stackId": "rust-lang"});
    post(&app, format!("{user}/goals"), other).await;
    assert_eq!(
        start_page().await,
        "/profile",
        "the next one has no path yet"
    );
    // Signing in says it too, so the client opens the right page at once.
    let demo = post(&app, SESSIONS, json!({"demo": true})).await.json();
    assert_eq!(demo["startPage"], "/progress");
}
