//! Handlers for `/api/v1/home-stacks` (routes 3 and 4).

use axum::extract::{Path, State};

use crate::api::dto::home_stack::{HomeStack, HomeStackPage};
use crate::api::extract::{Json, Query};
use crate::api::paging::PageQuery;
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET /api/v1/home-stacks?q=&cursor=&limit=`: every home stack.
pub async fn list_home_stacks(
    State(state): State<AppState>,
    Query(page): Query<PageQuery>,
) -> ApiResult<Json<HomeStackPage>> {
    let request = page.parse()?;
    Ok(Json(state.home_stack.list(&request).into()))
}

/// `GET /api/v1/home-stacks/{stack_id}`: the card of a home stack (its label).
pub async fn get_home_stack(
    State(state): State<AppState>,
    Path(stack): Path<String>,
) -> ApiResult<Json<HomeStack>> {
    Ok(Json(state.home_stack.get(&stack)?.into()))
}
