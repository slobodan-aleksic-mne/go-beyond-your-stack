//! Handlers for `/api/v1/users/{user_id}/skills/{skill_id}/explanations` (route 52).

use axum::extract::State;
use axum::http::StatusCode;
use uuid::Uuid;

use crate::api::dto::skill_explanation::{SkillExplanation, SkillExplanationCreate};
use crate::api::extract::{Json, Path, UserParam};
use crate::domain::SkillId;
use crate::error::ApiResult;
use crate::state::AppState;

/// `POST …/skills/{skill_id}/explanations {kind}`: the AI's answer to one fixed action (201
/// with no `Location`: the answer has no URL of its own; 503 when the AI is off or fails).
pub async fn create_skill_explanation(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, skill)): Path<(Uuid, Uuid)>,
    Json(body): Json<SkillExplanationCreate>,
) -> ApiResult<(StatusCode, Json<SkillExplanation>)> {
    let answer = (state.skill_explanation)
        .create(user, SkillId(skill), &body.kind)
        .await?;
    Ok((StatusCode::CREATED, Json(answer.into())))
}
