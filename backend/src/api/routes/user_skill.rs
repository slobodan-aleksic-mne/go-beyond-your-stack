//! Routes for `/api/v1/users/{user_id}/skills` (ROUTES.md 21–24).

use axum::{
    Router,
    routing::{get, patch},
};

use crate::api::handlers::user_skill;
use crate::state::AppState;

/// The profile skill routes, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/users/{user_id}/skills",
            get(user_skill::list_user_skills).post(user_skill::create_user_skill),
        )
        .route(
            "/v1/users/{user_id}/skills/{skill_id}",
            patch(user_skill::update_user_skill).delete(user_skill::delete_user_skill),
        )
}
