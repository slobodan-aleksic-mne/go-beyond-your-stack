//! Handlers for `/api/v1/onboarding-checks` (route 10).

use axum::extract::State;

use crate::api::dto::onboarding_check::{OnboardingCheck, OnboardingCheckCreate};
use crate::api::extract::Json;
use crate::error::ApiResult;
use crate::state::AppState;

/// `POST /api/v1/onboarding-checks`: the draft checked step by step; nothing is saved, so the
/// answer is 200 with no `Location`.
pub async fn create_onboarding_check(
    State(state): State<AppState>,
    Json(body): Json<OnboardingCheckCreate>,
) -> ApiResult<Json<OnboardingCheck>> {
    let (draft, confirmed) = body.into_parts();
    let view = state.onboarding_check.create(draft, &confirmed).await?;
    Ok(Json(view.into()))
}
