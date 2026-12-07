//! Handlers for `/api/v1/users/{user_id}/skill-options` (route 25).

use axum::extract::State;

use crate::api::dto::user_skill_option::{UserSkillOptionPage, UserSkillOptionQuery};
use crate::api::extract::{Json, Query, UserParam};
use crate::api::paging::PageQuery;
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET /api/v1/users/{user_id}/skill-options?q=&cursor=&limit=&for=`: skills to add.
pub async fn list_user_skill_options(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Query(page): Query<PageQuery>,
    Query(query): Query<UserSkillOptionQuery>,
) -> ApiResult<Json<UserSkillOptionPage>> {
    let request = page.parse()?;
    let options = state
        .user_skill_option
        .list(user, &request, query.purpose.as_deref());
    Ok(Json(options.await?.into()))
}
