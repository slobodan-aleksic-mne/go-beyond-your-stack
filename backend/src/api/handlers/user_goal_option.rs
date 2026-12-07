//! Handlers for `/api/v1/users/{user_id}/goal-options` (route 38).

use axum::extract::State;

use crate::api::dto::user_goal_option::UserGoalOptionList;
use crate::api::extract::{Json, UserParam};
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET /api/v1/users/{user_id}/goal-options`: goal stacks from the home stack, project ideas.
pub async fn list_user_goal_options(
    State(state): State<AppState>,
    UserParam(user): UserParam,
) -> ApiResult<Json<UserGoalOptionList>> {
    Ok(Json(state.user_goal_option.list(user).await?.into()))
}
