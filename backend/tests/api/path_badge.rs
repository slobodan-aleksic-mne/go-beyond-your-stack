//! Route 49, `…/paths/{path_id}/badges`: one path's badges, finished goals' too.

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use crate::api::path_progress_report::latest_path;
use crate::api::skill_checklist_item::mark_done;
use crate::support::ana::new_user;
use crate::support::{get, pg_app, post};

#[sqlx::test(migrations = false)]
async fn a_finished_goals_badges_stay_after_the_next_goal(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = new_user(&app, "Mia").await;
    post(
        &app,
        format!("{user}/goals"),
        json!({"type": "stack", "stackId": "rust-lang"}),
    )
    .await;
    let path = post(&app, format!("{user}/paths"), json!({})).await.json();
    for item in path["timeline"].as_array().unwrap() {
        if item["isStep"] == true {
            mark_done(&app, &user, item["id"].as_str().unwrap()).await;
        }
    }
    let id = latest_path(&app, &user).await;
    post(
        &app,
        format!("{user}/goals"),
        json!({"type": "stack", "stackId": "elixir"}),
    )
    .await;
    let reply = get(app.clone(), &format!("{user}/paths/{id}/badges")).await;
    assert_eq!(reply.status, StatusCode::OK);
    let badges = reply.json();
    assert_eq!(badges["title"], "Rust");
    assert_eq!(badges["earned"], badges["total"]);
    assert!(
        badges["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|b| b["isNew"] == false)
    );
}

#[sqlx::test(migrations = false)]
async fn another_path_has_no_badges_here(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = new_user(&app, "Mia").await;
    post(
        &app,
        format!("{user}/goals"),
        json!({"type": "stack", "stackId": "rust-lang"}),
    )
    .await;
    let none = uuid::Uuid::now_v7();
    let reply = get(app.clone(), &format!("{user}/paths/{none}/badges")).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}
