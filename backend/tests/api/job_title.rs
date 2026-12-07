//! Route 7, `GET /api/v1/job-titles`: general titles only, searched and paged.

use axum::http::StatusCode;
use sqlx::PgPool;

use crate::support::in_memory::Store;
use crate::support::{get, memory_app, pg_app};

#[tokio::test]
async fn titles_are_searched_and_paged() {
    let app = memory_app(&Store::seeded());
    let all = get(app.clone(), "/api/v1/job-titles?limit=2").await.json();
    assert_eq!(all["items"][0]["value"], "Backend Engineer");
    assert_eq!(all["items"][0]["label"], "Backend Engineer");
    assert_eq!(all["nextCursor"], "2");
    let data = get(app.clone(), "/api/v1/job-titles?q=DATA").await.json();
    assert_eq!(data["total"], 3);
    let none = get(app.clone(), "/api/v1/job-titles?q=Elixir").await.json();
    assert_eq!(none["total"], 0);
    let bad = get(app, "/api/v1/job-titles?limit=0").await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = false)]
async fn postgres_lists_the_seeded_titles_in_order(pool: PgPool) {
    let app = pg_app(&pool).await;
    let page = get(app, "/api/v1/job-titles?q=engineer&limit=1")
        .await
        .json();
    assert_eq!(page["items"][0]["value"], "Backend Engineer");
}
