//! `SkillContentService`: a step's notes (route 51). With AI assistance on, the AI's transfer
//! note and lesson, written once per skill, target level and home language, checked and
//! cached; when it is off or fails, the plan's template, labelled with the reason.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::domain::skill_content::{
    AiNotes, CodeFacts, SWITCHED_OFF, StepContent, UNAVAILABLE, step_code, template_content,
    with_ai,
};
use crate::domain::{SkillId, UserId};
use crate::ports::{ContentKey, LlmClient, SkillContentRepository};
use crate::services::journey::Journeys;
use crate::services::prompts::{StepFacts, step_notes};
use crate::services::{ServiceError, ServiceResult};

/// The step notes use case.
#[derive(Debug)]
pub struct SkillContentService {
    journeys: Arc<Journeys>,
    llm: Arc<dyn LlmClient>,
    cache: Arc<dyn SkillContentRepository>,
}

impl SkillContentService {
    /// A service over the journeys, the model and the notes cache.
    #[must_use]
    pub fn new(
        journeys: Arc<Journeys>,
        llm: Arc<dyn LlmClient>,
        cache: Arc<dyn SkillContentRepository>,
    ) -> Self {
        Self {
            journeys,
            llm,
            cache,
        }
    }

    /// The notes of `skill`'s step on the current goal's path; 404 when it is no step of it.
    pub async fn list(&self, user: UserId, skill: SkillId) -> ServiceResult<StepContent> {
        let journey = self.journeys.open(user).await?;
        let step = (journey.steps.iter())
            .find(|s| s.skill_id == skill)
            .ok_or(ServiceError::NotFound("skill"))?;
        let settings = self.journeys.settings.get(user).await?;
        // What the user knows: the profile, other finished goals and this path's finished steps.
        let finished = journey.steps[..journey.done].iter().map(|s| s.skill_id);
        let known: BTreeSet<String> = (journey.have.iter().copied().chain(finished))
            .filter_map(|id| journey.graph.get(id))
            .map(|n| n.name.clone())
            .collect();
        let name = (journey.graph.get(skill)).map_or(step.short.as_str(), |n| n.name.as_str());
        let catalog = &self.journeys.catalog;
        let home_stack = journey.user.home_stack.as_deref();
        let facts = CodeFacts {
            home_stack,
            goal: &journey.goal.goal.stack,
            name,
            known: &known,
        };
        let code = step_code(catalog, step, facts);
        if !settings.ai_assistance {
            return Ok(template_content(&journey.plan, step, code, SWITCHED_OFF));
        }
        let template = template_content(&journey.plan, step, code, UNAVAILABLE);
        // The notes are shared by everyone with the same home chain, so the prompt names only
        // that chain: nothing one user typed reaches another user's notes.
        let chain = home_stack.and_then(|h| catalog.home_chain(h));
        let home = chain.and_then(|c| c.names.first().cloned());
        let key = ContentKey {
            skill,
            target: step.target,
            home: chain.map(|c| c.names.join(" / ")).unwrap_or_default(),
        };
        // The cache is a shortcut: when it fails, the notes are written again.
        let cached = (self.cache.get(&key).await)
            .inspect_err(|error| tracing::warn!(%error, "step notes cache unreadable"))
            .ok()
            .flatten();
        let notes = if cached.is_some() {
            cached
        } else {
            let facts = StepFacts {
                skill: name,
                target: step.target,
                goal: &journey.plan.target,
                home: home.as_deref(),
                known: chain
                    .map(|c| c.names.iter().map(String::as_str).collect())
                    .unwrap_or_default(),
                why: &template.why,
                exercise: &template.exercise.prompt,
            };
            self.write(&key, &facts).await
        };
        Ok(match notes {
            Some(notes) => with_ai(template, notes, home.as_deref()),
            None => template,
        })
    }

    /// Asks the model once, checks the reply and caches it; `None` when the AI fails.
    async fn write(&self, key: &ContentKey, facts: &StepFacts<'_>) -> Option<AiNotes> {
        let reply = self.llm.complete(&step_notes(facts)).await.ok()?;
        let notes = serde_json::from_value::<AiNotes>(reply)
            .ok()
            .and_then(AiNotes::checked);
        let Some(notes) = notes else {
            tracing::warn!(skill = %key.skill.0, "the AI's step notes broke the rules; template shown");
            return None;
        };
        if let Err(error) = self.cache.put(key, &notes).await {
            tracing::warn!(%error, "step notes not cached; the next view asks again");
        }
        Some(notes)
    }
}
