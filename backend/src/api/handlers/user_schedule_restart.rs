//! Handlers for `/api/v1/users/{user_id}/schedule-restarts` (route 59).

use axum::extract::State;
use axum::http::StatusCode;

use crate::api::dto::user_schedule_restart::UserScheduleRestart;
use crate::api::extract::{Json, UserParam};
use crate::error::ApiResult;
use crate::state::AppState;

/// `POST …/schedule-restarts`: "Recalculate" starts the plan again from today (201, no
/// `Location`: a restart has no URL of its own).
pub async fn create_user_schedule_restart(
    State(state): State<AppState>,
    UserParam(user): UserParam,
) -> ApiResult<(StatusCode, Json<UserScheduleRestart>)> {
    let status = state.user_schedule_restart.create(user).await?;
    Ok((StatusCode::CREATED, Json(status.into())))
}
