//! A user's goals (`user_goals`).

use async_trait::async_trait;

use crate::domain::project_skill::GoalStart;
use crate::domain::{UserGoal, UserGoalId, UserId, UserProject};
use crate::ports::RepoError;

/// Reads goals and switches the active one.
#[async_trait]
pub trait UserGoalRepository: Send + Sync + std::fmt::Debug {
    /// The user's goals, newest first.
    async fn list(&self, user: UserId) -> Result<Vec<UserGoal>, RepoError>;

    /// Makes `goal` the active one in one transaction: the current goal steps aside, and an
    /// unfinished goal the same as `start.goal` comes back (with its path and its own reviewed
    /// suggestions) instead of a new one. A conflict when
    /// `start` expects it back and it is gone.
    async fn choose(&self, user: UserId, start: &GoalStart) -> Result<UserGoal, RepoError>;

    /// Marks the goal finished now and adds `project` (what a finished role or project goal
    /// leaves on the profile) in one transaction; a goal already finished changes nothing.
    async fn finish(
        &self,
        user: UserId,
        goal: UserGoalId,
        project: Option<&UserProject>,
    ) -> Result<(), RepoError>;
}
