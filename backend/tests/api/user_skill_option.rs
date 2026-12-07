//! Route 25, `GET /api/v1/users/{user_id}/skill-options`: the skills a user can add, with what
//! they hold greyed out.

use axum::http::StatusCode;
use serde_json::json;
use uuid::Uuid;

use crate::support::ana::ana_draft;
use crate::support::in_memory::Store;
use crate::support::{get, memory_app, post};

#[tokio::test]
async fn held_skills_are_listed_last_and_parents_held_are_not_brought() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let user = post(&app, "/api/v1/users", ana_draft(&store)).await.json()["userId"].clone();
    let uri = format!(
        "/api/v1/users/{}/skill-options?q=d&limit=50",
        user.as_str().unwrap()
    );
    let page = get(app.clone(), &uri).await.json();
    let items = page["items"].as_array().unwrap();
    let django = items.iter().find(|i| i["name"] == "Django").unwrap();
    assert_eq!(django["unavailable"], "You have it");
    let custom = items.last().unwrap();
    assert_eq!(
        (&custom["name"], &custom["custom"]),
        (&json!("d"), &json!(true))
    );
    let before_custom = &items[items.len() - 2];
    assert_eq!(
        before_custom["unavailable"], "You have it",
        "held skills come last"
    );
    let flask = format!(
        "/api/v1/users/{}/skill-options?q=flask",
        user.as_str().unwrap()
    );
    let flask = get(app, &flask).await.json();
    assert_eq!(flask["items"][0]["parents"], json!([]), "Python is held");
}

#[tokio::test]
async fn unknown_users_and_purposes_are_refused() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let unknown = format!("/api/v1/users/{}/skill-options?q=go", Uuid::now_v7());
    assert_eq!(
        get(app.clone(), &unknown).await.status,
        StatusCode::NOT_FOUND
    );
    let user = post(&app, "/api/v1/users", ana_draft(&store)).await.json()["userId"].clone();
    let uri = format!(
        "/api/v1/users/{}/skill-options?q=go&for=gap",
        user.as_str().unwrap()
    );
    let reply = get(app, &uri).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.json()["fields"]["for"], "Unknown purpose: gap.");
}
