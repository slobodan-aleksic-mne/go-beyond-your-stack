//! Routes for `…/quizzes/{quiz_id}/attempts` (ROUTES.md 55).

use axum::{Router, routing::post};

use crate::api::handlers::quiz_attempt;
use crate::state::AppState;

/// The quiz attempt route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/users/{user_id}/skills/{skill_id}/quizzes/{quiz_id}/attempts",
        post(quiz_attempt::create_quiz_attempt),
    )
}
