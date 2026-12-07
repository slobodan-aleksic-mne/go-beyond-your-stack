//! `UserGoalPreviewService`: the dry run of a goal switch (route 39). No writes and no lock: it
//! reads the current journey and the goal's journey as a switch would find it.

use std::sync::Arc;

use crate::domain::user_goal::GoalChoice;
use crate::domain::user_goal_preview::{GoalPreview, PreviewSide, goal_preview};
use crate::domain::{GoalKind, UserGoal, UserGoalId, UserId};
use crate::ports::JobTitleRepository;
use crate::services::ServiceResult;
use crate::services::journey::{Journey, Journeys};

/// The goal preview use case.
#[derive(Debug)]
pub struct UserGoalPreviewService {
    journeys: Arc<Journeys>,
    titles: Arc<dyn JobTitleRepository>,
}

/// The preview's view of `journey`.
fn side(journey: &Journey) -> PreviewSide<'_> {
    PreviewSide {
        title: &journey.goal.goal.title,
        steps: &journey.steps,
        done: journey.done,
        version: journey.version(),
    }
}

impl UserGoalPreviewService {
    /// A service over the journeys and the role titles.
    #[must_use]
    pub fn new(journeys: Arc<Journeys>, titles: Arc<dyn JobTitleRepository>) -> Self {
        Self { journeys, titles }
    }

    /// What switching to `choice` would keep, start and put aside; 404 for an unknown user,
    /// 422 for a choice the goal route refuses too.
    pub async fn create(&self, user: UserId, choice: &GoalChoice) -> ServiceResult<GoalPreview> {
        let profile = self.journeys.users.get(user).await?;
        let roles = self.titles.list().await?;
        let goal = choice.resolve(&self.journeys.catalog, &roles)?;
        let goals = self.journeys.goals.list(user).await?;
        let current = (self.journeys.latest(user).await?).filter(|j| j.goal.is_open());
        let same =
            (current.as_ref()).filter(|j| j.goal.is_same(&goal) && goal.kind != GoalKind::Project);
        if let Some(j) = same {
            return Ok(goal_preview(true, Some(side(j)), side(j), j.per_week));
        }
        // A switch back resumes the same unfinished goal; otherwise a new one starts.
        let stored = (goals.iter())
            .find(|g| g.finished_at.is_none() && g.is_same(&goal))
            .cloned()
            .unwrap_or(UserGoal {
                id: UserGoalId::new(),
                user,
                goal,
                is_active: true,
                finished_at: None,
            });
        let target = self.journeys.of(profile, stored, &goals).await?;
        let per_week = target.per_week;
        Ok(goal_preview(
            false,
            current.as_ref().map(side),
            side(&target),
            per_week,
        ))
    }
}
