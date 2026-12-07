//! Handlers for `/api/v1/users/{user_id}/goal-previews` (route 39).

use axum::extract::State;

use crate::api::dto::user_goal::UserGoalCreate;
use crate::api::dto::user_goal_preview::UserGoalPreview;
use crate::api::extract::{Json, UserParam};
use crate::error::ApiResult;
use crate::state::AppState;

/// `POST /api/v1/users/{user_id}/goal-previews`: what switching to the goal would keep, start
/// and put aside. Nothing is written.
pub async fn create_user_goal_preview(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Json(body): Json<UserGoalCreate>,
) -> ApiResult<Json<UserGoalPreview>> {
    let preview = state.user_goal_preview.create(user, &body.into()).await?;
    Ok(Json(preview.into()))
}
