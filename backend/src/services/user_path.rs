//! `UserPathService`: building the path from the gap (version 1) and every replan after it: a
//! gap edit on a built path saves the next version, keeping finished steps.

use std::sync::Arc;

use crate::domain::UserId;
use crate::domain::skill_completion::{GoalFinish, finished_project};
use crate::domain::stack_plan::edits::GapEdit;
use crate::domain::user_gap_item::GapMove;
use crate::domain::user_path::{first_version, next_version};
use crate::domain::{UserPath, UserPathId};
use crate::ports::Clock;
use crate::services::journey::{Journey, Journeys};
use crate::services::{ServiceError, ServiceResult};

mod page;

pub use page::{PathPage, PathSummary, page_of};

/// Why a goal with nothing left to learn gets no path.
const NOTHING_LEFT: &str =
    "You finished everything this goal needs. Add a skill to the gap, or choose another goal.";

/// The path use cases.
#[derive(Debug)]
pub struct UserPathService {
    journeys: Arc<Journeys>,
    clock: Arc<dyn Clock>,
    is_ai_configured: bool,
}

impl UserPathService {
    /// A service over the journeys and the clock; `is_ai_configured` is false when no provider can answer.
    #[must_use]
    pub fn new(journeys: Arc<Journeys>, clock: Arc<dyn Clock>, is_ai_configured: bool) -> Self {
        Self {
            journeys,
            clock,
            is_ai_configured,
        }
    }

    /// Saves `edits` to the journey's gap; on a built path also the next version, checked
    /// against the version the journey was read at (409 when another was saved meanwhile).
    /// An edit that leaves only finished steps finishes the goal with it. Returns the confirmation.
    pub async fn replan(
        &self,
        journey: &Journey,
        edits: &[GapEdit],
        change: GapMove,
        name: &str,
    ) -> ServiceResult<String> {
        let verb = match change {
            GapMove::Add => "added to",
            GapMove::Remove => "removed from",
        };
        let (user, goal) = (journey.user.id, journey.goal.id);
        if !journey.is_built() {
            self.journeys
                .gap_items
                .save(user, goal, edits, None, 0)
                .await?;
            return Ok(format!("{name} {verb} your gap"));
        }
        let after = journey.trail_after(edits);
        let mut path = next_version(journey.trail.all(), &after, change, name, journey.per_week);
        path.finish = after.is_complete().then(|| GoalFinish {
            project: finished_project(&journey.goal.goal, after.all(), self.clock.this_year()),
        });
        let version = journey.version();
        self.journeys
            .gap_items
            .save(user, goal, edits, Some(&path), version)
            .await?;
        Ok(format!(
            "{name} {verb} your gap · saved as path version {}; finished steps stay done",
            version + 1
        ))
    }

    /// Builds version 1 from the open goal's gap and returns its page; 409 when it is built
    /// already or every step is done on another path.
    pub async fn create(&self, user: UserId) -> ServiceResult<PathPage> {
        let journey = self.journeys.open(user).await?;
        if journey.is_built() {
            return Err(ServiceError::Conflict("Your path is already built.".into()));
        }
        if journey.trail.is_complete() {
            return Err(ServiceError::Conflict(NOTHING_LEFT.into()));
        }
        let path = first_version(journey.trail.all());
        self.journeys
            .paths
            .create(user, journey.goal.id, &path)
            .await?;
        self.page(user, None).await
    }

    /// The current goal's versions, oldest first (none before the path is built).
    pub async fn list(&self, user: UserId) -> ServiceResult<Vec<UserPath>> {
        let journey = self.journeys.latest(user).await?;
        Ok(journey.map(|j| j.versions).unwrap_or_default())
    }

    /// The page of the current goal's path; `path` must be one of its versions (404 otherwise,
    /// and before the path is built). The page always shows the latest version.
    pub async fn page(&self, user: UserId, path: Option<UserPathId>) -> ServiceResult<PathPage> {
        let journey = self.journeys.open(user).await?;
        let known = path.is_none_or(|id| journey.versions.iter().any(|v| v.id == id));
        let latest = journey.versions.last().filter(|_| known).cloned();
        let latest = latest.ok_or(ServiceError::NotFound("path"))?;
        let ai_notes = journey.ai && self.is_ai_configured;
        Ok(page_of(&journey, &self.journeys.catalog, latest, ai_notes))
    }

    /// Marks the path's change as seen; idempotent. 404 for another user's path.
    pub async fn see(&self, user: UserId, path: UserPathId) -> ServiceResult<()> {
        Ok(self.journeys.paths.see(user, path).await?)
    }
}
