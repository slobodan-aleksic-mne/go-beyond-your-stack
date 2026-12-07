//! Routes for `/api/v1/onboarding-checks` (ROUTES.md 10).

use axum::{Router, routing::post};

use crate::api::handlers::onboarding_check;
use crate::state::AppState;

/// The onboarding check route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/onboarding-checks",
        post(onboarding_check::create_onboarding_check),
    )
}
