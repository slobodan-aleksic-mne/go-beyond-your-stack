//! Handlers for `/api/v1/users/{user_id}/skills/{skill_id}/quizzes` (routes 53, 54).

use axum::extract::State;
use uuid::Uuid;

use crate::api::dto::skill_quiz::{SkillQuiz, SkillQuizList, SkillQuizQuery};
use crate::api::extract::{Json, Path, Query, UserParam};
use crate::domain::{SkillId, SkillQuizId};
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET …/skills/{skill_id}/quizzes`: the step's level quiz as its first attempt (503 when
/// AI assistance is off or the AI fails).
pub async fn list_skill_quizzes(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, skill)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<SkillQuizList>> {
    let quiz = state.skill_quiz.list(user, SkillId(skill)).await?;
    Ok(Json(SkillQuizList {
        items: vec![quiz.into()],
    }))
}

/// `GET …/skills/{skill_id}/quizzes/{quiz_id}?attempt=`: the quiz as attempt `n`.
pub async fn get_skill_quiz(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, skill, quiz)): Path<(Uuid, Uuid, Uuid)>,
    Query(query): Query<SkillQuizQuery>,
) -> ApiResult<Json<SkillQuiz>> {
    let attempt = query.attempt.unwrap_or(1);
    let sheet = (state.skill_quiz)
        .get(user, SkillId(skill), SkillQuizId(quiz), attempt)
        .await?;
    Ok(Json(sheet.into()))
}
