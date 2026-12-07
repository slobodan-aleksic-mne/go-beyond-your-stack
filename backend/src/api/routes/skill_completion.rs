//! Routes for `…/skills/{skill_id}/completions` (ROUTES.md 58).

use axum::{Router, routing::post};

use crate::api::handlers::skill_completion;
use crate::state::AppState;

/// The completion route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/users/{user_id}/skills/{skill_id}/completions",
        post(skill_completion::create_skill_completion),
    )
}
