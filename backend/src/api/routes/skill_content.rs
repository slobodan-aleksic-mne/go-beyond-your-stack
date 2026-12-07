//! Routes for `…/skills/{skill_id}/contents` (ROUTES.md 51).

use axum::{Router, routing::get};

use crate::api::handlers::skill_content;
use crate::state::AppState;

/// The step notes route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/users/{user_id}/skills/{skill_id}/contents",
        get(skill_content::list_skill_contents),
    )
}
