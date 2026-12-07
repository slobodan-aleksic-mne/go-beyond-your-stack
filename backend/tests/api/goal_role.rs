//! Route 6, `GET /api/v1/goal-roles`: the general titles a role goal can aim for.

use axum::http::StatusCode;

use crate::support::in_memory::Store;
use crate::support::{get, memory_app};

#[tokio::test]
async fn roles_are_the_general_titles() {
    let app = memory_app(&Store::seeded());
    let page = get(app.clone(), "/api/v1/goal-roles?q=backend")
        .await
        .json();
    assert_eq!(page["items"][0]["value"], "Backend Engineer");
    assert_eq!(page["total"], 1);
    let bad = get(app, "/api/v1/goal-roles?limit=0").await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);
}
