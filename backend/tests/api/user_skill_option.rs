//! Route 25, `GET /api/v1/users/{user_id}/skill-options`: the skills a user can add, with what
//! they hold greyed out.

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::api::user_gap_item::ana_elixir;
use crate::support::ana::{ana_draft, new_user};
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
    let user = post(&app, "/api/v1/users", ana_draft(&store)).await.json()["userId"].clone();
    let unknown = format!("/api/v1/users/{}/skill-options?q=go", Uuid::now_v7());
    assert_eq!(
        get(app.clone(), &unknown).await.status,
        StatusCode::NOT_FOUND
    );
    let uri = format!(
        "/api/v1/users/{}/skill-options?q=go&for=role",
        user.as_str().unwrap()
    );
    let reply = get(app, &uri).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.json()["fields"]["for"], "Unknown purpose: role.");
}

#[sqlx::test(migrations = false)]
async fn for_the_gap_its_own_skills_are_greyed_out(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let find = async |q: &str| {
        let url = format!("{user}/skill-options?for=gap&q={q}");
        get(app.clone(), &url).await.json()["items"][0].clone()
    };
    assert_eq!(find("elixir").await["unavailable"], "In your gap");
    assert_eq!(find("django").await["unavailable"], "You have it");
    let rest = find("rest").await;
    assert_eq!(
        (&rest["name"], &rest["unavailable"]),
        (&json!("REST API"), &Value::Null)
    );
    assert_eq!(rest["parents"], json!([]), "API is only a category");
    assert_eq!(find("oban").await["custom"], true);
    let sam = new_user(&app, "Sam").await;
    let none = get(app, &format!("{sam}/skill-options?for=gap&q=go")).await;
    assert_eq!(none.status, StatusCode::NOT_FOUND, "no goal yet");
}
