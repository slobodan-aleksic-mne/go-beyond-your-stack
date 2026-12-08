//! `SkillExplanationService`: the AI's answer to one fixed "explain more" action on a step
//! (route 52), written once per step and kind, checked and cached. Off or failing, it answers
//! 503 with a plain reason; the step's notes and exercise work without it.

use std::sync::Arc;

use crate::domain::skill_content::ExplainKind;
use crate::domain::skill_explanation::{AiAnswer, Explanation, OFF, UNAVAILABLE, action, answered};
use crate::domain::validation::FieldErrors;
use crate::domain::{SkillId, UserId};
use crate::ports::{LlmClient, SkillExplanationRepository};
use crate::services::journey::Journeys;
use crate::services::prompts;
use crate::services::step_ask::StepAsk;
use crate::services::{ServiceError, ServiceResult};

/// The "explain more" use case.
#[derive(Debug)]
pub struct SkillExplanationService {
    journeys: Arc<Journeys>,
    llm: Arc<dyn LlmClient>,
    cache: Arc<dyn SkillExplanationRepository>,
}

impl SkillExplanationService {
    /// A service over the journeys, the model and the answers cache.
    #[must_use]
    pub fn new(
        journeys: Arc<Journeys>,
        llm: Arc<dyn LlmClient>,
        cache: Arc<dyn SkillExplanationRepository>,
    ) -> Self {
        Self {
            journeys,
            llm,
            cache,
        }
    }

    /// The answer to `kind` on `skill`'s step; 422 for an unknown kind, 404 when it is no step
    /// of the path or the step does not offer `kind`, 503 when the AI is off or fails.
    pub async fn create(
        &self,
        user: UserId,
        skill: SkillId,
        kind: &str,
    ) -> ServiceResult<Explanation> {
        let Some(kind) = ExplainKind::parse(kind) else {
            let mut errors = FieldErrors::default();
            errors.add("kind", "Pick one of the explain actions.");
            return Err(errors.into());
        };
        let journey = self.journeys.open(user).await?;
        let step = (journey.trail.all().iter())
            .find(|s| s.skill_id == skill)
            .ok_or(ServiceError::NotFound("skill"))?;
        let ask = StepAsk::of(&journey, step, &self.journeys.catalog);
        let action =
            action(kind, ask.home.as_deref()).ok_or(ServiceError::NotFound("explanation"))?;
        if !self.journeys.settings.get(user).await?.ai_assistance {
            return Err(ServiceError::AiUnavailable(OFF.into()));
        }
        // The cache is a shortcut: when it fails, the answer is written again.
        let cached = (self.cache.get(&ask.key, kind).await)
            .inspect_err(|error| tracing::warn!(%error, "explanations cache unreadable"))
            .ok()
            .flatten();
        let answer = match cached {
            Some(answer) => answer,
            None => self.write(&ask, kind).await?,
        };
        Ok(answered(action, answer))
    }

    /// Asks the model once, checks the answer and caches it; 503 when the AI fails.
    async fn write(&self, ask: &StepAsk, kind: ExplainKind) -> ServiceResult<AiAnswer> {
        let unavailable = || ServiceError::AiUnavailable(UNAVAILABLE.into());
        let reply = (self
            .llm
            .complete(&prompts::explanation(&ask.facts(), kind))
            .await)
            .inspect_err(|error| tracing::warn!(%error, "explanation not written"))
            .map_err(|_| unavailable())?;
        let Some(answer) = serde_json::from_value::<AiAnswer>(reply)
            .ok()
            .and_then(AiAnswer::checked)
        else {
            tracing::warn!(kind = kind.as_str(), "the AI's explanation broke the rules");
            return Err(unavailable());
        };
        if let Err(error) = self.cache.put(&ask.key, kind, &answer).await {
            tracing::warn!(%error, "explanation not cached; the next ask writes it again");
        }
        Ok(answer)
    }
}
