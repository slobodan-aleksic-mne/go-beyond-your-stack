//! Routes for `/api/v1/users/{user_id}/goal-previews` (ROUTES.md 39).

use axum::{Router, routing::post};

use crate::api::handlers::user_goal_preview;
use crate::state::AppState;

/// The goal preview route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/users/{user_id}/goal-previews",
        post(user_goal_preview::create_user_goal_preview),
    )
}
