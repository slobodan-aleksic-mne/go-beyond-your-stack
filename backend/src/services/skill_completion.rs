//! `SkillCompletionService`: marking the current step done (route 58). It changes progress,
//! never the level. The last step finishes the goal; a role or project goal then joins the
//! profile's projects.

use std::sync::Arc;

use crate::domain::skill_checklist_item::{CompletionError, checklist, items_of, may_complete};
use crate::domain::skill_completion::finished_project;
use crate::domain::stack_plan::Trail;
use crate::domain::validation::FieldErrors;
use crate::domain::{SkillId, UserId};
use crate::ports::Clock;
use crate::services::journey::Journeys;
use crate::services::{ServiceError, ServiceResult};

/// The completion use case.
#[derive(Debug)]
pub struct SkillCompletionService {
    journeys: Arc<Journeys>,
    clock: Arc<dyn Clock>,
}

impl SkillCompletionService {
    /// A service over the journeys and the clock.
    #[must_use]
    pub fn new(journeys: Arc<Journeys>, clock: Arc<dyn Clock>) -> Self {
        Self { journeys, clock }
    }

    /// Marks `skill`'s step done: 409 unless it is the current step, 422 while exercise items
    /// are left. Sending it again for a finished step changes nothing.
    pub async fn create(&self, user: UserId, skill: SkillId) -> ServiceResult<()> {
        let journey = self.journeys.open(user).await?;
        let trail = &journey.trail;
        if trail.finished().iter().any(|s| s.skill_id == skill) {
            return Ok(());
        }
        let current = trail.current();
        let completions = &self.journeys.completions;
        let ticked = match current.filter(|s| s.skill_id == skill) {
            Some(_) => completions.ticked(user, skill).await?,
            None => Vec::new(),
        };
        let count = current.map_or(0, |s| items_of(&journey.plan, s).len());
        let step =
            may_complete(current, skill, &checklist(count, &ticked)).map_err(|e| match e {
                CompletionError::NotCurrent => ServiceError::Conflict(e.to_string()),
                CompletionError::Unfinished => {
                    let mut errors = FieldErrors::default();
                    errors.add("skillId", e.to_string());
                    ServiceError::Invalid(errors)
                }
            })?;
        completions
            .complete(user, skill, step.target.max(1))
            .await?;
        // A later step may be done already, on another goal's path.
        let mut reached = journey.reached.clone();
        reached.insert(skill, step.target.max(1));
        if !Trail::reached(trail.all().to_vec(), &reached).is_complete() {
            return Ok(());
        }
        let year = self.clock.this_year();
        let project = finished_project(&journey.goal.goal, trail.all(), year);
        let goals = &self.journeys.goals;
        goals
            .finish(user, journey.goal.id, project.as_ref())
            .await?;
        Ok(())
    }
}
