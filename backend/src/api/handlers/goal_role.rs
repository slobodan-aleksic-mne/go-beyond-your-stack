//! Handlers for `/api/v1/goal-roles` (route 6).

use axum::extract::State;

use crate::api::dto::goal_role::GoalRolePage;
use crate::api::extract::{Json, Query};
use crate::api::paging::PageQuery;
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET /api/v1/goal-roles?q=&cursor=&limit=`: the general roles a goal can aim for.
pub async fn list_goal_roles(
    State(state): State<AppState>,
    Query(page): Query<PageQuery>,
) -> ApiResult<Json<GoalRolePage>> {
    let request = page.parse()?;
    Ok(Json(state.goal_role.list(&request).await?.into()))
}
