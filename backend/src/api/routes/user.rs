//! Routes for `/api/v1/users` (ROUTES.md 13–15).

use axum::{
    Router,
    routing::{get, post},
};

use crate::api::handlers::user;
use crate::state::AppState;

/// The user routes, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/users", post(user::create_user))
        .route(
            "/v1/users/{user_id}",
            get(user::get_user).patch(user::update_user),
        )
}
