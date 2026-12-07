//! Handlers for `…/skills/{skill_id}/quizzes/{quiz_id}/attempts` (route 55).

use axum::extract::State;
use axum::http::StatusCode;
use uuid::Uuid;

use crate::api::dto::quiz_attempt::{QuizAttempt, QuizAttemptCreate};
use crate::api::extract::{Json, Path, UserParam};
use crate::domain::{SkillId, SkillQuizId};
use crate::error::ApiResult;
use crate::state::AppState;

/// `POST …/quizzes/{quiz_id}/attempts`: the API's score of the answers (201 with no `Location`:
/// an attempt is not stored; 422 unless every question has one of its options).
pub async fn create_quiz_attempt(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, skill, quiz)): Path<(Uuid, Uuid, Uuid)>,
    Json(body): Json<QuizAttemptCreate>,
) -> ApiResult<(StatusCode, Json<QuizAttempt>)> {
    let score = (state.quiz_attempt)
        .create(user, SkillId(skill), SkillQuizId(quiz), &body.answers)
        .await?;
    Ok((StatusCode::CREATED, Json(score.into())))
}
