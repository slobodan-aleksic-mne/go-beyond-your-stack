//! Route 59, `…/schedule-restarts`: "Recalculate" starts the study plan again from today.

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::ana::new_user;
use crate::support::{pg_app, post};

#[sqlx::test(migrations = false)]
async fn a_restart_without_a_path_has_no_finish_date(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = new_user(&app, "Mia").await;
    let reply = post(&app, format!("{user}/schedule-restarts"), json!({})).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    let body = reply.json();
    assert_eq!(
        (body["perWeek"].clone(), body["finish"].clone()),
        (json!("7.5 h a week"), Value::Null)
    );
    post(
        &app,
        format!("{user}/goals"),
        json!({"type": "stack", "stackId": "rust-lang"}),
    )
    .await;
    let reply = post(&app, format!("{user}/schedule-restarts"), json!({})).await;
    assert_eq!(
        reply.json()["finish"],
        Value::Null,
        "the path is not built yet"
    );
    let nobody = format!("/api/v1/users/{}", uuid::Uuid::now_v7());
    let reply = post(&app, format!("{nobody}/schedule-restarts"), json!({})).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}
