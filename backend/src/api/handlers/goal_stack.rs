//! Handlers for `/api/v1/goal-stacks` (route 5).

use axum::extract::State;

use crate::api::dto::goal_stack::{GoalStackPage, GoalStackQuery};
use crate::api::extract::{Json, Query};
use crate::api::paging::PageQuery;
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET /api/v1/goal-stacks?home=&q=&cursor=&limit=`: the goal stacks, nearest first.
pub async fn list_goal_stacks(
    State(state): State<AppState>,
    Query(page): Query<PageQuery>,
    Query(query): Query<GoalStackQuery>,
) -> ApiResult<Json<GoalStackPage>> {
    let request = page.parse()?;
    let home = query.home.unwrap_or_default();
    Ok(Json(state.goal_stack.list(&home, &request).into()))
}
