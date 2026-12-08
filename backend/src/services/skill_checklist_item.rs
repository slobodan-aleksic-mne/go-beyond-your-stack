//! `SkillChecklistItemService`: a step's exercise checklist (route 56) and ticking one item
//! (route 57). Ticking changes progress only, never a level.

use std::sync::Arc;

use crate::domain::skill_checklist_item::{Checklist, checklist, items_of};
use crate::domain::stack_plan::steps::Step;
use crate::domain::{SkillId, UserId};
use crate::services::journey::{Journey, Journeys};
use crate::services::{ServiceError, ServiceResult};

/// The checklist use cases.
#[derive(Debug)]
pub struct SkillChecklistItemService {
    journeys: Arc<Journeys>,
}

/// The step of the open path that teaches `skill`; 404 when none does.
pub fn step_of(journey: &Journey, skill: SkillId) -> ServiceResult<&Step> {
    (journey.trail.all().iter())
        .find(|s| s.skill_id == skill)
        .ok_or(ServiceError::NotFound("step"))
}

impl SkillChecklistItemService {
    /// A service over the journeys.
    #[must_use]
    pub fn new(journeys: Arc<Journeys>) -> Self {
        Self { journeys }
    }

    /// The checklist of `skill`'s step; 404 without a goal or for a skill that is no step.
    pub async fn list(&self, user: UserId, skill: SkillId) -> ServiceResult<Checklist> {
        let journey = self.journeys.open(user).await?;
        let step = step_of(&journey, skill)?;
        let ticked = self.journeys.completions.ticked(user, skill).await?;
        Ok(checklist(items_of(&journey.plan, step).len(), &ticked))
    }

    /// Ticks or unticks item `item` of `skill`'s step; idempotent. 404 for an item the step
    /// does not have.
    pub async fn update(
        &self,
        user: UserId,
        skill: SkillId,
        item: u8,
        done: bool,
    ) -> ServiceResult<()> {
        let journey = self.journeys.open(user).await?;
        let step = step_of(&journey, skill)?;
        if usize::from(item) >= items_of(&journey.plan, step).len() {
            return Err(ServiceError::NotFound("checklist item"));
        }
        let completions = &self.journeys.completions;
        Ok(completions.tick(user, skill, item, done).await?)
    }
}
