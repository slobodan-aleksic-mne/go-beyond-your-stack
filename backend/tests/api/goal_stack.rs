//! Route 5, `GET /api/v1/goal-stacks?home=`: the chains minus the home row, nearest first, with
//! the head start the home stack's skills give.

use axum::http::StatusCode;
use sqlx::PgPool;

use crate::support::in_memory::Store;
use crate::support::{get, memory_app, pg_app};

#[tokio::test]
async fn goals_for_a_home_stack_carry_distance_and_head_start() {
    let app = memory_app(&Store::seeded());
    let url = "/api/v1/goal-stacks?home=Python%20%2F%20Django&q=phoenix";
    let page = get(app.clone(), url).await.json();
    let elixir = &page["items"][0];
    assert_eq!(elixir["value"], "elixir");
    assert_eq!(elixir["label"], "Elixir / Phoenix");
    assert_eq!(elixir["hint"], "Framework · Far · 38% head start");
    let mine = get(app.clone(), "/api/v1/goal-stacks?home=Python&q=python")
        .await
        .json();
    assert_eq!(mine["total"], 0, "the home row is left out");
    let all = get(app.clone(), "/api/v1/goal-stacks?q=python")
        .await
        .json();
    assert!(all["total"].as_u64().unwrap() > 0);
    let bad = get(app, "/api/v1/goal-stacks?cursor=x").await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = false)]
async fn postgres_serves_the_same_catalog(pool: PgPool) {
    let app = pg_app(&pool).await;
    let page = get(app, "/api/v1/goal-stacks?home=Python%20%2F%20Django&q=rust")
        .await
        .json();
    assert_eq!(page["items"][0]["value"], "rust-lang");
}
