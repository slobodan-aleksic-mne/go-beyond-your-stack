//! Routes for `/api/v1/skills` (ROUTES.md 2).

use axum::{Router, routing::get};

use crate::api::handlers::skill;
use crate::state::AppState;

/// The skill search, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route("/v1/skills", get(skill::search_skills))
}
