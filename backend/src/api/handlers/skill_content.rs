//! Handlers for `/api/v1/users/{user_id}/skills/{skill_id}/contents` (route 51).

use axum::extract::State;
use uuid::Uuid;

use crate::api::dto::skill_content::SkillContentList;
use crate::api::extract::{Json, Path, UserParam};
use crate::domain::SkillId;
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET …/skills/{skill_id}/contents`: the step's notes, as a list of one.
pub async fn list_skill_contents(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, skill)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<SkillContentList>> {
    let content = state.skill_content.list(user, SkillId(skill)).await?;
    Ok(Json(SkillContentList {
        items: vec![content.into()],
    }))
}
