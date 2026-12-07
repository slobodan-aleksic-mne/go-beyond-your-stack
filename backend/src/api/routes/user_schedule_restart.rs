//! Routes for `/api/v1/users/{user_id}/schedule-restarts` (ROUTES.md 59).

use axum::{Router, routing::post};

use crate::api::handlers::user_schedule_restart;
use crate::state::AppState;

/// The restart route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/users/{user_id}/schedule-restarts",
        post(user_schedule_restart::create_user_schedule_restart),
    )
}
