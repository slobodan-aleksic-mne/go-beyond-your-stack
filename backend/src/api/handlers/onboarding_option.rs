//! Handlers for `/api/v1/onboarding-options` (route 9).

use axum::extract::State;

use crate::api::dto::onboarding_option::OnboardingOptionList;
use crate::api::extract::Json;
use crate::state::AppState;

/// `GET /api/v1/onboarding-options`: the wizard's project examples and skill minimum.
pub async fn list_onboarding_options(State(state): State<AppState>) -> Json<OnboardingOptionList> {
    Json(state.onboarding_option.list().into())
}
