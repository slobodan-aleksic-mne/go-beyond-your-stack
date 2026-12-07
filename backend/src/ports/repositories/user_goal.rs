//! A user's goals (`user_goals`).

use async_trait::async_trait;

use crate::domain::{NewGoal, UserGoal, UserGoalId, UserId};
use crate::ports::RepoError;

/// Reads goals and switches the active one.
#[async_trait]
pub trait UserGoalRepository: Send + Sync + std::fmt::Debug {
    /// The user's goals, newest first.
    async fn list(&self, user: UserId) -> Result<Vec<UserGoal>, RepoError>;

    /// Makes `goal` the active one in one transaction: the current goal steps aside, and an
    /// unfinished goal the same as `goal` comes back (with its path) instead of a new one.
    async fn choose(&self, user: UserId, goal: &NewGoal) -> Result<UserGoal, RepoError>;

    /// Marks the goal finished now; a goal already finished keeps its time.
    async fn finish(&self, user: UserId, goal: UserGoalId) -> Result<(), RepoError>;
}
