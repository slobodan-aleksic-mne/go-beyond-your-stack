//! Routes 19–20, `/api/v1/users/{user_id}/settings`: the AI assistance switch and the study
//! plan, each changed on its own and checked against its choices.

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::ana::new_user;
use crate::support::in_memory::Store;
use crate::support::{get, memory_app, patch, pg_app};

#[tokio::test]
async fn a_new_user_has_ai_on_and_a_weekday_plan() {
    let app = memory_app(&Store::seeded());
    let uri = format!("{}/settings", new_user(&app, "Sam").await);
    let reply = get(app, &uri).await;
    assert_eq!(reply.status, StatusCode::OK);
    let items = reply.json()["items"].clone();
    assert_eq!(
        items[0],
        json!({"id": "ai-assistance", "value": true, "choices": []})
    );
    assert_eq!(
        (&items[1]["id"], &items[1]["value"]),
        (&json!("study-hours"), &json!(1.5))
    );
    assert_eq!(
        items[1]["choices"][0],
        json!({"value": 0.5, "label": "0.5 h"})
    );
    assert_eq!(items[2]["value"], json!([1, 2, 3, 4, 5]));
    assert_eq!(
        items[2]["choices"][6],
        json!({"value": 0.0, "label": "Sun"})
    );
}

#[tokio::test]
async fn each_setting_changes_on_its_own() {
    let app = memory_app(&Store::seeded());
    let uri = format!("{}/settings", new_user(&app, "Sam").await);
    let set = |id: &str, value| patch(&app, format!("{uri}/{id}"), json!({ "value": value }));
    assert_eq!(
        set("ai-assistance", json!(false)).await.json()["value"],
        false
    );
    assert_eq!(set("study-hours", json!(3)).await.json()["value"], 3.0);
    assert_eq!(
        set("study-days", json!([6, 0])).await.json()["value"],
        json!([0, 6])
    );
    let items = get(app.clone(), &uri).await.json()["items"].clone();
    assert_eq!(
        (&items[0]["value"], &items[1]["value"]),
        (&json!(false), &json!(3.0))
    );
}

#[tokio::test]
async fn wrong_values_settings_and_users_are_refused() {
    let app = memory_app(&Store::seeded());
    let uri = format!("{}/settings", new_user(&app, "Sam").await);
    let set = |id: &str, body| patch(&app, format!("{uri}/{id}"), body);
    let hours = set("study-hours", json!({"value": 2.5})).await;
    assert_eq!(hours.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        hours.json()["fields"]["value"],
        "Pick one of the hour choices."
    );
    let flag = set("ai-assistance", json!({"value": [1]})).await;
    assert_eq!(flag.status, StatusCode::UNPROCESSABLE_ENTITY);
    let theme = set("theme", json!({"value": true})).await;
    assert_eq!(theme.status, StatusCode::NOT_FOUND);
    let text = set("study-days", json!({"value": "mon"})).await;
    assert_eq!(text.status, StatusCode::BAD_REQUEST);
    let unknown = format!("/api/v1/users/{}/settings", Uuid::now_v7());
    assert_eq!(
        get(app.clone(), &unknown).await.status,
        StatusCode::NOT_FOUND
    );
    let off = patch(
        &app,
        format!("{unknown}/ai-assistance"),
        json!({"value": true}),
    )
    .await;
    assert_eq!(off.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = false)]
async fn postgres_keeps_settings_and_restarts_the_plan(pool: PgPool) {
    let app = pg_app(&pool).await;
    let uri = format!("{}/settings", new_user(&app, "Sam").await);
    let back = sqlx::query("UPDATE users SET plan_started_on = current_date - 3");
    back.execute(&pool).await.unwrap();
    let today = "SELECT bool_and(plan_started_on = current_date) FROM users";
    let started = || sqlx::query_scalar::<_, bool>(today).fetch_one(&pool);
    patch(
        &app,
        format!("{uri}/ai-assistance"),
        json!({"value": false}),
    )
    .await;
    assert!(!started().await.unwrap(), "the AI switch keeps the plan");
    patch(&app, format!("{uri}/study-days"), json!({"value": [2, 4]})).await;
    assert!(started().await.unwrap(), "a study setting restarts it");
    let items = get(app.clone(), &uri).await.json()["items"].clone();
    assert_eq!(
        (&items[0]["value"], &items[2]["value"]),
        (&json!(false), &json!([2, 4]))
    );
    let unknown = format!("/api/v1/users/{}/settings", Uuid::now_v7());
    assert_eq!(
        get(app.clone(), &unknown).await.status,
        StatusCode::NOT_FOUND
    );
    let off = patch(
        &app,
        format!("{unknown}/ai-assistance"),
        json!({"value": true}),
    )
    .await;
    assert_eq!(off.status, StatusCode::NOT_FOUND);
}
