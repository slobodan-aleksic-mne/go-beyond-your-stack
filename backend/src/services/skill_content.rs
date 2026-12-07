//! `SkillContentService`: a step's notes (route 51). Until the AI writes them, every step shows
//! its template, labelled, with the notice saying why.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::domain::skill_content::{
    CodeFacts, SWITCHED_OFF, StepContent, UNAVAILABLE, step_code, template_content,
};
use crate::domain::{SkillId, UserId};
use crate::services::journey::Journeys;
use crate::services::{ServiceError, ServiceResult};

/// The step notes use case.
#[derive(Debug)]
pub struct SkillContentService {
    journeys: Arc<Journeys>,
}

impl SkillContentService {
    /// A service over the journeys.
    #[must_use]
    pub fn new(journeys: Arc<Journeys>) -> Self {
        Self { journeys }
    }

    /// The notes of `skill`'s step on the current goal's path; 404 when it is no step of it.
    pub async fn list(&self, user: UserId, skill: SkillId) -> ServiceResult<StepContent> {
        let journey = self.journeys.open(user).await?;
        let step = (journey.steps.iter())
            .find(|s| s.skill_id == skill)
            .ok_or(ServiceError::NotFound("skill"))?;
        let settings = self.journeys.settings.get(user).await?;
        let notice = if settings.ai_assistance {
            UNAVAILABLE
        } else {
            SWITCHED_OFF
        };
        // What the user knows: the profile, other finished goals and this path's finished steps.
        let finished = journey.steps[..journey.done].iter().map(|s| s.skill_id);
        let known: BTreeSet<String> = (journey.have.iter().copied().chain(finished))
            .filter_map(|id| journey.graph.get(id))
            .map(|n| n.name.clone())
            .collect();
        let name = (journey.graph.get(skill)).map_or(step.short.as_str(), |n| n.name.as_str());
        let facts = CodeFacts {
            home_stack: journey.user.home_stack.as_deref(),
            goal: &journey.goal.goal.stack,
            name,
            known: &known,
        };
        let code = step_code(&self.journeys.catalog, step, facts);
        Ok(template_content(&journey.plan, step, code, notice))
    }
}
