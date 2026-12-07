//! Routes for `/api/v1/sessions` (ROUTES.md 16–18).

use axum::{
    Router,
    routing::{get, post},
};

use crate::api::handlers::session;
use crate::state::AppState;

/// The session routes, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/sessions", post(session::create_session))
        .route(
            "/v1/sessions/{session_id}",
            get(session::get_session).delete(session::delete_session),
        )
}
