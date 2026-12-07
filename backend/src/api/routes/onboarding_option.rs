//! Routes for `/api/v1/onboarding-options` (ROUTES.md 9).

use axum::{Router, routing::get};

use crate::api::handlers::onboarding_option;
use crate::state::AppState;

/// The onboarding options route, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/v1/onboarding-options",
        get(onboarding_option::list_onboarding_options),
    )
}
