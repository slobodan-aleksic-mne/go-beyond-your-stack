//! A goal's path versions (`user_paths`, `user_path_steps`).

use async_trait::async_trait;

use crate::domain::{NewPath, SkillId, UserGoalId, UserId, UserPath, UserPathId};
use crate::ports::RepoError;

/// Reads and saves path versions.
#[async_trait]
pub trait UserPathRepository: Send + Sync + std::fmt::Debug {
    /// The goal's versions, oldest first.
    async fn list(&self, goal: UserGoalId) -> Result<Vec<UserPath>, RepoError>;

    /// The skills of the version's steps as they were saved, in order (the capstone too).
    async fn steps(&self, path: UserPathId) -> Result<Vec<SkillId>, RepoError>;

    /// Saves version 1 of the goal's path; a version saved meanwhile is a conflict.
    async fn create(
        &self,
        user: UserId,
        goal: UserGoalId,
        path: &NewPath,
    ) -> Result<UserPath, RepoError>;

    /// Marks the version's change as seen; idempotent. `NotFound` for another user's path.
    async fn see(&self, user: UserId, path: UserPathId) -> Result<(), RepoError>;
}
