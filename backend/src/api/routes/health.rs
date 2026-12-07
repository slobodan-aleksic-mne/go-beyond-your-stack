//! Routes for `/api/health`. No version: infrastructure that never changes.

use axum::{Router, routing::get};

use crate::api::handlers::health;
use crate::state::AppState;

/// `GET /health`, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route("/health", get(health::get_health))
}
