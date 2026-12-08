//! `UserGapItemService`: the gap of the current goal (route 40) and its edits (routes 41–43):
//! add a graph or custom skill (its missing parents first), remove one. On a built path every
//! edit is a replan that saves the next version.

use std::sync::Arc;

use crate::domain::stack_plan::edits::GapEdit;
use crate::domain::user_gap_item::{GapEditError, GapMove};
use crate::domain::validation::FieldErrors;
use crate::domain::{SkillId, UserId};
use crate::services::journey::Journeys;
use crate::services::{ServiceError, ServiceResult, UserPathService};
use crate::views::user_gap_item::GapView;

mod adding;
mod custom;
mod review;
mod view;

pub use adding::Adding;
pub use custom::CustomAdd;

pub use view::gap_of;

/// A skill to add: one from the graph, or a custom one by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GapAdd {
    /// A stored skill.
    Skill(SkillId),
    /// A custom skill by name, created when missing, with the draft it is added with.
    Custom(String, CustomAdd),
}

/// The gap use cases.
#[derive(Debug)]
pub struct UserGapItemService {
    journeys: Arc<Journeys>,
    paths: Arc<UserPathService>,
}

/// A refused edit as the service reports it.
#[allow(
    clippy::needless_pass_by_value,
    reason = "`map_err` hands the error over by value"
)]
pub(crate) fn refused(error: GapEditError) -> ServiceError {
    let text = error.to_string();
    match error {
        GapEditError::NotInGap => ServiceError::NotFound("gap item"),
        GapEditError::Finished(_)
        | GapEditError::AlreadyIn(_)
        | GapEditError::AlreadyKnown(_)
        | GapEditError::Stale => ServiceError::Conflict(text),
        GapEditError::LastSkill | GapEditError::Complete => {
            let mut errors = FieldErrors::default();
            errors.add("skillId", text);
            ServiceError::Invalid(errors)
        }
    }
}

impl UserGapItemService {
    /// A service over the journeys and the path use cases.
    #[must_use]
    pub fn new(journeys: Arc<Journeys>, paths: Arc<UserPathService>) -> Self {
        Self { journeys, paths }
    }

    /// The journeys this service reads.
    #[must_use]
    pub fn journeys(&self) -> &Arc<Journeys> {
        &self.journeys
    }

    /// The current goal's gap; `None` before any goal. 404 for an unknown user.
    pub async fn list(&self, user: UserId) -> ServiceResult<Option<GapView>> {
        let journey = self.journeys.latest(user).await?;
        Ok(journey.map(|j| gap_of(&j, &self.journeys.catalog)))
    }

    /// Adds `add` to the open goal's gap; returns the skill and the confirmation. `seen` is the
    /// version the client looked at (409 when another was saved since).
    pub async fn create(
        &self,
        user: UserId,
        add: &GapAdd,
        seen: Option<u32>,
    ) -> ServiceResult<(SkillId, String)> {
        let journey = self.journeys.open(user).await?;
        journey.gap_state().seen(seen).map_err(refused)?;
        let Adding { edits, skill, name } = self.adding(&journey, add, false).await?;
        Ok((
            skill,
            self.paths
                .replan(&journey, &edits, GapMove::Add, &name)
                .await?,
        ))
    }

    /// Removes `skill` from the open goal's gap; finished steps stay (409).
    pub async fn delete(
        &self,
        user: UserId,
        skill: SkillId,
        seen: Option<u32>,
    ) -> ServiceResult<String> {
        let journey = self.journeys.open(user).await?;
        let state = journey.gap_state();
        state.seen(seen).map_err(refused)?;
        let name = state.remove(skill).map_err(refused)?;
        self.paths
            .replan(&journey, &[GapEdit::Remove(skill)], GapMove::Remove, &name)
            .await
    }
}
