//! Routes for `…/paths/{path_id}/progress-reports` (ROUTES.md 50).

use axum::{Router, routing::get};

use crate::api::handlers::path_progress_report;
use crate::state::AppState;

/// The progress report route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/users/{user_id}/paths/{path_id}/progress-reports",
        get(path_progress_report::list_path_progress_reports),
    )
}
