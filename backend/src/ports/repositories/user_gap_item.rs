//! The gap edits of a goal (`user_gap_items`): removed plan skills and added skills.

use async_trait::async_trait;

use crate::domain::project_skill::ProjectSkill;
use crate::domain::stack_plan::edits::{GapEdit, GapEdits};
use crate::domain::{NewPath, UserGoalId, UserId};
use crate::ports::RepoError;

/// Reads and writes gap edits.
#[async_trait]
pub trait UserGapItemRepository: Send + Sync + std::fmt::Debug {
    /// The goal's edits, oldest first.
    async fn edits(&self, goal: UserGoalId) -> Result<GapEdits, RepoError>;

    /// The skills suggested for the goal's project, with their review, in the order suggested.
    async fn suggestions(&self, goal: UserGoalId) -> Result<Vec<ProjectSkill>, RepoError>;

    /// Saves `edits` in order, and with a built path the next version (`path`) and the
    /// goal's end when that version finishes it, in one transaction. A conflict when the goal's latest version is not `expected` (0 before the
    /// path is built) or the goal is no longer active; `NotFound` for another user's goal.
    async fn save(
        &self,
        user: UserId,
        goal: UserGoalId,
        edits: &[GapEdit],
        path: Option<&NewPath>,
        expected: u32,
    ) -> Result<(), RepoError>;
}
