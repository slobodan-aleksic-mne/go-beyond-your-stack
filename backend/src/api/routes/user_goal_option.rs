//! Routes for `/api/v1/users/{user_id}/goal-options` (ROUTES.md 38).

use axum::{Router, routing::get};

use crate::api::handlers::user_goal_option;
use crate::state::AppState;

/// The goal option route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/users/{user_id}/goal-options",
        get(user_goal_option::list_user_goal_options),
    )
}
