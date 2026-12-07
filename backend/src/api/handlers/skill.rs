//! Handlers for `/api/v1/skills` (route 2).

use axum::extract::State;

use crate::api::dto::skill::{SkillPage, SkillQuery};
use crate::api::extract::{Json, Query};
use crate::api::paging::PageQuery;
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET /api/v1/skills?q=&cursor=&limit=&exclude=&custom=`: the skill search every dropdown uses.
pub async fn search_skills(
    State(state): State<AppState>,
    Query(page): Query<PageQuery>,
    Query(query): Query<SkillQuery>,
) -> ApiResult<Json<SkillPage>> {
    let request = page.parse()?;
    let found = (state.skill)
        .search(&request, query.excluded(), query.custom.unwrap_or(true))
        .await?;
    Ok(Json(found.into()))
}
