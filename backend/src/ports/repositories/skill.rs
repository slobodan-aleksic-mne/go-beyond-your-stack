//! The skill graph and custom skills (`skills`, `skill_relations`).

use async_trait::async_trait;

use crate::domain::SkillId;
use crate::ports::RepoError;

/// Reads skills.
#[async_trait]
pub trait SkillRepository: Send + Sync + std::fmt::Debug {
    /// Which of `ids` exist, in any order.
    async fn existing(&self, ids: &[SkillId]) -> Result<Vec<SkillId>, RepoError>;
}
