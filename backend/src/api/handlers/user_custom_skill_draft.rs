//! Handlers for `/api/v1/users/{user_id}/custom-skill-drafts` (route 26).

use axum::extract::State;

use crate::api::dto::user_custom_skill_draft::{UserCustomSkillDraft, UserCustomSkillDraftCreate};
use crate::api::extract::{Json, UserParam};
use crate::error::ApiResult;
use crate::state::AppState;

/// `POST …/custom-skill-drafts {name, note}`: the AI's draft for a custom skill, or the
/// labelled template; 200, since the gap does not change until the skill is added.
pub async fn create_user_custom_skill_draft(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Json(body): Json<UserCustomSkillDraftCreate>,
) -> ApiResult<Json<UserCustomSkillDraft>> {
    let draft = (state.user_custom_skill_draft)
        .create(user, &body.name, &body.note)
        .await?;
    Ok(Json(draft.into()))
}
