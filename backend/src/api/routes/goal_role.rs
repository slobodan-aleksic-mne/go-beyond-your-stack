//! Routes for `/api/v1/goal-roles` (ROUTES.md 6).

use axum::{Router, routing::get};

use crate::api::handlers::goal_role;
use crate::state::AppState;

/// The goal role route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route("/v1/goal-roles", get(goal_role::list_goal_roles))
}
