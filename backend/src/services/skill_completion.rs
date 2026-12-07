//! `SkillCompletionService`: marking the current step done (route 58). It changes progress,
//! never the level. The last step finishes the goal; a role or project goal then joins the
//! profile's projects.

use std::sync::Arc;

use crate::domain::skill_checklist_item::{CompletionError, checklist, items_of, may_complete};
use crate::domain::skill_completion::finished_project;
use crate::domain::stack_plan::steps::done_count;
use crate::domain::validation::FieldErrors;
use crate::domain::{SkillId, UserId};
use crate::ports::{Clock, UserProjectRepository};
use crate::services::journey::Journeys;
use crate::services::{ServiceError, ServiceResult};

/// The completion use case.
#[derive(Debug)]
pub struct SkillCompletionService {
    journeys: Arc<Journeys>,
    projects: Arc<dyn UserProjectRepository>,
    clock: Arc<dyn Clock>,
}

impl SkillCompletionService {
    /// A service over the journeys, the projects and the clock.
    #[must_use]
    pub fn new(
        journeys: Arc<Journeys>,
        projects: Arc<dyn UserProjectRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            journeys,
            projects,
            clock,
        }
    }

    /// Marks `skill`'s step done: 409 unless it is the current step, 422 while exercise items
    /// are left. Sending it again for a finished step changes nothing.
    pub async fn create(&self, user: UserId, skill: SkillId) -> ServiceResult<()> {
        let journey = self.journeys.open(user).await?;
        if journey.steps[..journey.done]
            .iter()
            .any(|s| s.skill_id == skill)
        {
            return Ok(());
        }
        let current = journey.steps.get(journey.done);
        let completions = &self.journeys.completions;
        let ticked = match current.filter(|s| s.skill_id == skill) {
            Some(_) => completions.ticked(user, skill).await?,
            None => Vec::new(),
        };
        let count = current.map_or(0, |s| items_of(&journey.plan, s).len());
        may_complete(current, skill, &checklist(count, &ticked)).map_err(|e| match e {
            CompletionError::NotCurrent => ServiceError::Conflict(e.to_string()),
            CompletionError::Unfinished => {
                let mut errors = FieldErrors::default();
                errors.add("skillId", e.to_string());
                ServiceError::Invalid(errors)
            }
        })?;
        let step = &journey.steps[journey.done];
        completions
            .complete(user, skill, step.target.max(1))
            .await?;
        // A later step may be done already, on another goal's path.
        let mut reached = journey.reached.clone();
        reached.insert(skill, step.target.max(1));
        if done_count(&journey.steps, &reached) < journey.steps.len() {
            return Ok(());
        }
        self.journeys.goals.finish(user, journey.goal.id).await?;
        let year = self.clock.this_year();
        if let Some(project) = finished_project(&journey.goal.goal, &journey.steps, year) {
            self.projects.save(user, &project, &[], true).await?;
        }
        Ok(())
    }
}
