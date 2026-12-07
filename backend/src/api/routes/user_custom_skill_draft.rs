//! Routes for `/api/v1/users/{user_id}/custom-skill-drafts` (ROUTES.md 26).

use axum::{Router, routing::post};

use crate::api::handlers::user_custom_skill_draft;
use crate::state::AppState;

/// The custom skill draft route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/users/{user_id}/custom-skill-drafts",
        post(user_custom_skill_draft::create_user_custom_skill_draft),
    )
}
