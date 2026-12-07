//! `QuizAttemptService`: scores an attempt at a level quiz (route 55). The API checks every
//! answer against the stored quiz: one level per right answer, never below 1. Scoring needs
//! no AI, so a quiz already shown can be finished even if the AI goes down meanwhile.

use std::sync::Arc;

use crate::domain::skill_quiz::{Answers, QuizScore, score};
use crate::domain::{SkillId, SkillQuizId, UserId};
use crate::services::ServiceResult;
use crate::services::skill_quiz::SkillQuizService;

/// The quiz attempt use case.
#[derive(Debug)]
pub struct QuizAttemptService {
    quizzes: Arc<SkillQuizService>,
}

impl QuizAttemptService {
    /// A service over the quiz service.
    #[must_use]
    pub fn new(quizzes: Arc<SkillQuizService>) -> Self {
        Self { quizzes }
    }

    /// The score of `answers` to quiz `id`; 422 unless every question has one of its options.
    pub async fn create(
        &self,
        user: UserId,
        skill: SkillId,
        id: SkillQuizId,
        answers: &Answers,
    ) -> ServiceResult<QuizScore> {
        let stored = self.quizzes.stored(user, skill, id).await?;
        Ok(score(&stored.quiz.questions, answers)?)
    }
}
