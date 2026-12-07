//! Progress per skill (`skill_completions`): the highest level reached, and the exercise
//! items ticked (`skill_checklist_items`).

use std::collections::HashMap;

use async_trait::async_trait;

use crate::domain::{SkillId, UserId};
use crate::ports::RepoError;

/// Reads and writes progress.
#[async_trait]
pub trait SkillCompletionRepository: Send + Sync + std::fmt::Debug {
    /// The highest level reached per skill.
    async fn reached(&self, user: UserId) -> Result<HashMap<SkillId, u8>, RepoError>;

    /// Records the step done at `level` (only ever raised); idempotent.
    async fn complete(&self, user: UserId, skill: SkillId, level: u8) -> Result<(), RepoError>;

    /// The exercise items ticked for the skill, by index.
    async fn ticked(&self, user: UserId, skill: SkillId) -> Result<Vec<u8>, RepoError>;

    /// Ticks or unticks one item; idempotent.
    async fn tick(
        &self,
        user: UserId,
        skill: SkillId,
        item: u8,
        done: bool,
    ) -> Result<(), RepoError>;
}
