//! Routes for `/api/v1/users/{user_id}/goals` (ROUTES.md 36–37).

use axum::{Router, routing::get};

use crate::api::handlers::user_goal;
use crate::state::AppState;

/// The goal routes, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/users/{user_id}/goals",
        get(user_goal::list_user_goals).post(user_goal::create_user_goal),
    )
}
