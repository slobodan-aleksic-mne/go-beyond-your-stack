//! Routes for `/api/v1/users/{user_id}/gap-previews` (ROUTES.md 44).

use axum::{Router, routing::post};

use crate::api::handlers::user_gap_preview;
use crate::state::AppState;

/// The gap preview route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/users/{user_id}/gap-previews",
        post(user_gap_preview::create_user_gap_preview),
    )
}
