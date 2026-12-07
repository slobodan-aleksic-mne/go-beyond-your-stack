//! Routes for `/api/v1/goal-stacks` (ROUTES.md 5).

use axum::{Router, routing::get};

use crate::api::handlers::goal_stack;
use crate::state::AppState;

/// The goal stack route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route("/v1/goal-stacks", get(goal_stack::list_goal_stacks))
}
