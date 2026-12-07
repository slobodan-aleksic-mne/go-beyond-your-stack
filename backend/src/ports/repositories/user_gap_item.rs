//! The gap edits of a goal (`user_gap_items`): removed plan skills and added skills.

use async_trait::async_trait;

use crate::domain::stack_plan::edits::GapEdits;
use crate::domain::{NewPath, SkillId, UserGoalId, UserId};
use crate::ports::RepoError;

/// One gap edit to save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GapEdit {
    /// Remove a plan skill (kept for history as `removed`).
    Remove(SkillId),
    /// Add a skill as the user's (`approved`, source `user`).
    Add {
        /// The skill.
        skill: SkillId,
        /// Added after the path was finished.
        after_capstone: bool,
    },
}

/// Reads and writes gap edits.
#[async_trait]
pub trait UserGapItemRepository: Send + Sync + std::fmt::Debug {
    /// The goal's edits, oldest first.
    async fn edits(&self, goal: UserGoalId) -> Result<GapEdits, RepoError>;

    /// Saves `edit`, and with a built path the next version, in one transaction; a version
    /// other than `expected` saved meanwhile is a conflict.
    async fn save(
        &self,
        user: UserId,
        goal: UserGoalId,
        edit: &GapEdit,
        version: Option<(&NewPath, u32)>,
    ) -> Result<(), RepoError>;
}
