//! Routes for `/api/v1/users/{user_id}/settings` (ROUTES.md 19–20).

use axum::{
    Router,
    routing::{get, patch},
};

use crate::api::handlers::user_setting;
use crate::state::AppState;

/// The settings routes, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/users/{user_id}/settings",
            get(user_setting::list_user_settings),
        )
        .route(
            "/v1/users/{user_id}/settings/{setting_id}",
            patch(user_setting::update_user_setting),
        )
}
