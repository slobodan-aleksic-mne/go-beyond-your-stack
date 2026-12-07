//! Routes for `…/skills/{skill_id}/explanations` (ROUTES.md 52).

use axum::{Router, routing::post};

use crate::api::handlers::skill_explanation;
use crate::state::AppState;

/// The "explain more" route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/users/{user_id}/skills/{skill_id}/explanations",
        post(skill_explanation::create_skill_explanation),
    )
}
