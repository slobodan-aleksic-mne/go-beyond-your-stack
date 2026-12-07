//! Routes 13–15, `/api/v1/users`: create a profile from the onboarding draft, read its header,
//! rename it or change its home stack.

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::ana::ana_draft;
use crate::support::in_memory::Store;
use crate::support::{get, memory_app, patch, pg_app, post};

const USERS: &str = "/api/v1/users";

#[tokio::test]
async fn a_draft_becomes_a_profile_with_its_facts() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let reply = post(&app, USERS, ana_draft(&store)).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    let user = reply.json();
    let uri = format!("{USERS}/{}", user["userId"].as_str().unwrap());
    assert_eq!(reply.headers["location"], uri.as_str());
    assert_eq!(
        (&user["displayName"], &user["homeStack"]),
        (&json!("Ana"), &json!("Python / Django"))
    );
    assert_eq!(
        (&user["badges"], &user["badgesToEarn"]),
        (&json!([]), &Value::Null)
    );
    assert_eq!(user["facts"][0]["value"], "6 years");
    assert_eq!(user["facts"][3]["value"], "Python · Strong");
    assert!(
        user["tagline"]
            .as_str()
            .unwrap()
            .starts_with("Choose a goal")
    );
    assert_eq!(get(app, &uri).await.json(), user);
}

#[tokio::test]
async fn a_newcomer_needs_only_a_name() {
    let reply = post(&memory_app(&Store::seeded()), USERS, json!({"name": "Sam"})).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.json()["homeStack"], "");
    assert_eq!(reply.json()["facts"][3]["value"], "None yet");
}

#[tokio::test]
async fn invalid_drafts_name_every_field() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let python = store.lock().skill_named("Python").0;
    let skill = json!({"skillId": python, "level": 0, "years": 61});
    let body = json!({"name": " ", "homeStack": "x".repeat(121), "skills": [skill, skill]});
    let reply = post(&app, USERS, body).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    let fields = &reply.json()["fields"];
    let level = format!("level:{python}");
    let years = format!("years:{python}");
    for field in ["name", "homeStack", "skills", &level, &years] {
        assert!(fields[field].is_string(), "{field}: {fields}");
    }
    let long = post(&app, USERS, json!({"name": "x".repeat(81)})).await;
    assert_eq!(long.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn an_unknown_skill_is_a_404_and_saves_nothing() {
    let store = Store::seeded();
    let skill = json!({"skillId": Uuid::now_v7(), "level": 3, "years": 1});
    let reply = post(
        &memory_app(&store),
        USERS,
        json!({"name": "Ana", "skills": [skill]}),
    )
    .await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_eq!(store.lock().users.len(), 0);
}

#[tokio::test]
async fn unknown_or_malformed_users_are_404_and_400() {
    let app = memory_app(&Store::seeded());
    let unknown = format!("{USERS}/{}", Uuid::now_v7());
    assert_eq!(
        get(app.clone(), &unknown).await.status,
        StatusCode::NOT_FOUND
    );
    let rename = patch(&app, &unknown, json!({"name": "Bo"})).await;
    assert_eq!(rename.status, StatusCode::NOT_FOUND);
    let malformed = get(app.clone(), "/api/v1/users/nope").await;
    assert_eq!(malformed.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        patch(&app, &unknown, json!({})).await.status,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn a_profile_is_renamed_and_its_home_stack_changed_or_cleared() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let created = post(&app, USERS, ana_draft(&store)).await;
    let uri = format!("{USERS}/{}", created.json()["userId"].as_str().unwrap());
    let renamed = patch(&app, &uri, json!({"name": " Ana M. "})).await;
    assert_eq!(renamed.json()["displayName"], "Ana M.");
    let moved = patch(&app, &uri, json!({"homeStack": "Go"})).await.json();
    assert_eq!(
        (&moved["homeStack"], &moved["displayName"]),
        (&json!("Go"), &json!("Ana M."))
    );
    let cleared = patch(&app, &uri, json!({"homeStack": ""})).await;
    assert_eq!(cleared.json()["homeStack"], "");
    let blank = patch(&app, &uri, json!({"name": ""})).await;
    assert_eq!(blank.status, StatusCode::UNPROCESSABLE_ENTITY);
    let long = patch(&app, &uri, json!({"homeStack": "x".repeat(121)})).await;
    assert_eq!(
        long.json()["fields"]["homeStack"],
        "Use at most 120 characters."
    );
}

#[sqlx::test(migrations = false)]
async fn postgres_creates_reads_and_updates_a_profile(pool: PgPool) {
    let app = pg_app(&pool).await;
    let created = post(&app, USERS, ana_draft(&Store::seeded())).await;
    assert_eq!(created.status, StatusCode::CREATED);
    let uri = format!("{USERS}/{}", created.json()["userId"].as_str().unwrap());
    assert_eq!(get(app.clone(), &uri).await.json(), created.json());
    let renamed = patch(&app, &uri, json!({"name": "Ana M."})).await.json();
    assert_eq!(
        (&renamed["displayName"], &renamed["facts"][1]["value"]),
        (&json!("Ana M."), &json!("2"))
    );
    let unknown = format!("{USERS}/{}", Uuid::now_v7());
    assert_eq!(
        get(app.clone(), &unknown).await.status,
        StatusCode::NOT_FOUND
    );
    let rename = patch(&app, &unknown, json!({"name": "Bo"})).await;
    assert_eq!(rename.status, StatusCode::NOT_FOUND);
}
