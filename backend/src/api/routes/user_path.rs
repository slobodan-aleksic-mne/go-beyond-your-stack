//! Routes for `/api/v1/users/{user_id}/paths` (ROUTES.md 45–48).

use axum::{Router, routing::get};

use crate::api::handlers::user_path;
use crate::state::AppState;

/// The path routes, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/users/{user_id}/paths",
            get(user_path::list_user_paths).post(user_path::create_user_path),
        )
        .route(
            "/v1/users/{user_id}/paths/{path_id}",
            get(user_path::get_user_path).patch(user_path::update_user_path),
        )
}
