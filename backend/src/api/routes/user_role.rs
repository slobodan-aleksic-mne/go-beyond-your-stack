//! Routes for `/api/v1/users/{user_id}/roles` (ROUTES.md 27–30).

use axum::{
    Router,
    routing::{get, put},
};

use crate::api::handlers::user_role;
use crate::state::AppState;

/// The role routes, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/users/{user_id}/roles",
            get(user_role::list_user_roles).post(user_role::create_user_role),
        )
        .route(
            "/v1/users/{user_id}/roles/{role_id}",
            put(user_role::update_user_role).delete(user_role::delete_user_role),
        )
}
