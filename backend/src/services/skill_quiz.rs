//! `SkillQuizService`: the level quiz of a skill step (routes 53, 54). Written once by the AI
//! per skill, target level and home stack, checked and stored with its answers; 503 with a
//! plain reason when AI assistance is off or the AI fails, so the user picks the level.

use std::sync::Arc;

use crate::domain::skill_quiz::{AiQuiz, OFF, QuizSheet, UNAVAILABLE, sheet};
use crate::domain::{SkillId, SkillQuizId, UserId};
use crate::ports::{LlmClient, SkillQuizRepository, StoredQuiz};
use crate::services::journey::Journeys;
use crate::services::prompts::level_quiz;
use crate::services::step_ask::StepAsk;
use crate::services::{ServiceError, ServiceResult};

/// The level quiz use case.
#[derive(Debug)]
pub struct SkillQuizService {
    journeys: Arc<Journeys>,
    llm: Arc<dyn LlmClient>,
    quizzes: Arc<dyn SkillQuizRepository>,
}

impl SkillQuizService {
    /// A service over the journeys, the model and the stored quizzes.
    #[must_use]
    pub fn new(
        journeys: Arc<Journeys>,
        llm: Arc<dyn LlmClient>,
        quizzes: Arc<dyn SkillQuizRepository>,
    ) -> Self {
        Self {
            journeys,
            llm,
            quizzes,
        }
    }

    /// The quiz of `skill`'s step as its first attempt, written now if it is new.
    pub async fn list(&self, user: UserId, skill: SkillId) -> ServiceResult<QuizSheet> {
        let stored = self.find(user, skill, None).await?;
        Ok(sheet(stored.id, stored.skill, &stored.quiz, 1))
    }

    /// The quiz `id` as attempt `attempt` (a retry moves the options).
    pub async fn get(
        &self,
        user: UserId,
        skill: SkillId,
        id: SkillQuizId,
        attempt: u32,
    ) -> ServiceResult<QuizSheet> {
        let stored = self.find(user, skill, Some(id)).await?;
        Ok(sheet(stored.id, stored.skill, &stored.quiz, attempt.max(1)))
    }

    /// The stored quiz `id` of `skill`'s step, for scoring (no AI needed).
    pub async fn stored(
        &self,
        user: UserId,
        skill: SkillId,
        id: SkillQuizId,
    ) -> ServiceResult<StoredQuiz> {
        self.step(user, skill).await?;
        self.by_id(skill, id).await
    }

    /// The quiz `id` when it tests `skill`; 404 otherwise.
    async fn by_id(&self, skill: SkillId, id: SkillQuizId) -> ServiceResult<StoredQuiz> {
        (self.quizzes.by_id(id).await?)
            .filter(|q| q.skill == skill)
            .ok_or(ServiceError::NotFound("quiz"))
    }

    /// The quiz `id`, or the step's quiz (written now if new) when `id` is `None`.
    async fn find(
        &self,
        user: UserId,
        skill: SkillId,
        id: Option<SkillQuizId>,
    ) -> ServiceResult<StoredQuiz> {
        let ask = self.step(user, skill).await?;
        if !self.journeys.settings.get(user).await?.ai_assistance {
            return Err(ServiceError::AiUnavailable(OFF.into()));
        }
        if let Some(id) = id {
            return self.by_id(skill, id).await;
        }
        if let Some(stored) = self.quizzes.get(&ask.key).await? {
            return Ok(stored);
        }
        let reply = (self.llm.complete(&level_quiz(&ask.facts())).await)
            .inspect_err(|error| tracing::warn!(%error, "level quiz not written; the user picks"))
            .map_err(|_| ServiceError::AiUnavailable(UNAVAILABLE.into()))?;
        let Some(quiz) = serde_json::from_value::<AiQuiz>(reply)
            .ok()
            .and_then(AiQuiz::checked)
        else {
            tracing::warn!(skill = %skill.0, "the AI's quiz broke the rules; the user picks");
            return Err(ServiceError::AiUnavailable(UNAVAILABLE.into()));
        };
        Ok(self.quizzes.put(&ask.key, &quiz).await?)
    }

    /// The step, ready to ask about; 404 unless `skill` is a skill step of the path.
    async fn step(&self, user: UserId, skill: SkillId) -> ServiceResult<StepAsk> {
        let journey = self.journeys.open(user).await?;
        let step = (journey.trail.all().iter())
            .find(|s| s.skill_id == skill && s.skill.is_some())
            .ok_or(ServiceError::NotFound("quiz"))?;
        Ok(StepAsk::of(&journey, step, &self.journeys.catalog))
    }
}
