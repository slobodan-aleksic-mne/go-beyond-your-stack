//! Route 39, `/api/v1/users/{user_id}/goal-previews`: the dry run of a goal switch.

use axum::Router;
use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::api::user_gap_item::{ana_elixir, card_ids, finish_step, gap};
use crate::support::ana::ana_draft;
use crate::support::in_memory::Store;
use crate::support::{get, pg_app, post};

/// The preview of switching `user` to `choice`.
async fn preview(app: &Router, user: &str, choice: Value) -> (StatusCode, Value) {
    let reply = post(app, format!("{user}/goal-previews"), choice).await;
    (reply.status, reply.json())
}

/// The rows' kinds.
fn kinds(preview: &Value) -> Vec<String> {
    (preview["rows"].as_array().unwrap().iter())
        .map(|r| r["kind"].as_str().unwrap().to_owned())
        .collect()
}

#[sqlx::test(migrations = false)]
async fn a_first_goal_starts_the_first_path(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = post(&app, "/api/v1/users", ana_draft(&Store::seeded()))
        .await
        .json();
    let url = format!("/api/v1/users/{}", user["userId"].as_str().unwrap());
    let (status, p) = preview(&app, &url, json!({"type": "stack", "stackId": "elixir"})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(p["isCurrent"], false);
    assert_eq!(p["versionText"], "starts your first path");
    assert_eq!(p["change"]["version"], "No path → Elixir / Phoenix");
    assert_eq!(p["change"]["kept"], json!([]));
    assert_ne!(p["change"]["added"], json!([]));
    assert_eq!(
        get(app.clone(), &format!("{url}/goals")).await.json()["items"],
        json!([])
    );
}

#[sqlx::test(migrations = false)]
async fn the_current_goal_changes_nothing(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let elixir = json!({"type": "stack", "stackId": "elixir"});
    let (_, p) = preview(&app, &user, elixir.clone()).await;
    assert_eq!(
        (p["isCurrent"].clone(), p["change"].clone()),
        (json!(true), Value::Null)
    );
    assert_eq!(p["versionText"], "your current goal");
    post(&app, format!("{user}/paths"), json!({})).await;
    assert_eq!(
        preview(&app, &user, elixir).await.1["versionText"],
        "version 1"
    );
    let project = json!({"type": "project", "description": "A live chat"});
    assert_eq!(preview(&app, &user, project).await.1["isCurrent"], false);
}

#[sqlx::test(migrations = false)]
async fn a_switch_puts_the_built_path_aside_and_a_switch_back_resumes_it(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let ids = card_ids(&gap(&app, &user).await);
    post(&app, format!("{user}/paths"), json!({})).await;
    finish_step(&pool, &user, &ids[0]).await;
    let rust = json!({"type": "stack", "stackId": "rust"});
    let (_, p) = preview(&app, &user, rust.clone()).await;
    assert_eq!(p["versionText"], "starts a new path");
    assert_eq!(kinds(&p), ["add", "remove", "history"]);
    assert_eq!(p["change"]["version"], "Elixir / Phoenix → Rust / Axum");
    assert_eq!(p["change"]["kept"].as_array().unwrap().len(), 1);
    assert_ne!(p["change"]["removed"], json!([]));
    post(&app, format!("{user}/goals"), rust).await;
    let (_, back) = preview(&app, &user, json!({"type": "stack", "stackId": "elixir"})).await;
    assert_eq!(back["versionText"], "comes back at version 1");
    assert_eq!(kinds(&back), ["kept", "add"]);
}

#[sqlx::test(migrations = false)]
async fn unknown_goals_are_422_and_unknown_users_404(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let (status, _) = preview(&app, &user, json!({"type": "stack", "stackId": "cobol"})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let nobody = format!("/api/v1/users/{}", Uuid::nil());
    let (status, _) = preview(&app, &nobody, json!({"type": "stack", "stackId": "rust"})).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
