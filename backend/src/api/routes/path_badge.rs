//! Routes for `…/paths/{path_id}/badges` (ROUTES.md 49).

use axum::{Router, routing::get};

use crate::api::handlers::path_badge;
use crate::state::AppState;

/// The badge route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/users/{user_id}/paths/{path_id}/badges",
        get(path_badge::list_path_badges),
    )
}
