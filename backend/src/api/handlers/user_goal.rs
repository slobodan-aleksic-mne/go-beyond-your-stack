//! Handlers for `/api/v1/users/{user_id}/goals` (routes 36 and 37).

use axum::extract::State;

use crate::api::dto::user_goal::{UserGoal, UserGoalCreate, UserGoalList};
use crate::api::extract::{Created, Json, UserParam};
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET /api/v1/users/{user_id}/goals`: the current goal with its card, and the home stack offer.
pub async fn list_user_goals(
    State(state): State<AppState>,
    UserParam(user): UserParam,
) -> ApiResult<Json<UserGoalList>> {
    Ok(Json(state.user_goal.list(user).await?.into()))
}

/// `POST /api/v1/users/{user_id}/goals`: makes the choice the active goal (201).
pub async fn create_user_goal(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Json(body): Json<UserGoalCreate>,
) -> ApiResult<Created<UserGoal>> {
    let item = state.user_goal.create(user, &body.into()).await?;
    Ok(Created {
        location: format!("/api/v1/users/{}/goals/{}", user.0, item.goal.id.0),
        body: item.into(),
    })
}
