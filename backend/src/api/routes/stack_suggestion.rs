//! Routes for `/api/v1/stack-suggestions` (ROUTES.md 8).

use axum::{Router, routing::post};

use crate::api::handlers::stack_suggestion;
use crate::state::AppState;

/// The stack suggestion route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/stack-suggestions",
        post(stack_suggestion::create_stack_suggestion),
    )
}
