//! Routes for `…/skills/{skill_id}/quizzes` (ROUTES.md 53, 54).

use axum::{Router, routing::get};

use crate::api::handlers::skill_quiz;
use crate::state::AppState;

/// The level quiz routes, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/users/{user_id}/skills/{skill_id}/quizzes",
            get(skill_quiz::list_skill_quizzes),
        )
        .route(
            "/v1/users/{user_id}/skills/{skill_id}/quizzes/{quiz_id}",
            get(skill_quiz::get_skill_quiz),
        )
}
