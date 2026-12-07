//! Routes for `/api/v1/users/{user_id}/skill-options` (ROUTES.md 25).

use axum::{Router, routing::get};

use crate::api::handlers::user_skill_option;
use crate::state::AppState;

/// The skill option route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/users/{user_id}/skill-options",
        get(user_skill_option::list_user_skill_options),
    )
}
