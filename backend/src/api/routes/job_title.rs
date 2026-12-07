//! Routes for `/api/v1/job-titles` (ROUTES.md 7).

use axum::{Router, routing::get};

use crate::api::handlers::job_title;
use crate::state::AppState;

/// The job title route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route("/v1/job-titles", get(job_title::list_job_titles))
}
