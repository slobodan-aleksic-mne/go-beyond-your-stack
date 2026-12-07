//! Handlers for `/api/v1/users/{user_id}/skills/{skill_id}/completions` (route 58).

use axum::extract::State;
use uuid::Uuid;

use crate::api::dto::skill_completion::SkillCompletion;
use crate::api::extract::{Created, Path, UserParam};
use crate::domain::SkillId;
use crate::error::ApiResult;
use crate::state::AppState;

/// `POST …/skills/{skill_id}/completions`: marks the current step done (201).
pub async fn create_skill_completion(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, skill)): Path<(Uuid, Uuid)>,
) -> ApiResult<Created<SkillCompletion>> {
    state.skill_completion.create(user, SkillId(skill)).await?;
    Ok(Created {
        location: format!("/api/v1/users/{}/skills/{skill}/completions", user.0),
        body: SkillCompletion { skill_id: skill },
    })
}
