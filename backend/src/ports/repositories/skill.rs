//! The skill graph and custom skills (`skills`, `skill_relations`).

use async_trait::async_trait;

use crate::domain::graph::GraphNode;
use crate::domain::{SkillId, UserId};
use crate::ports::RepoError;

/// Reads skills and stores custom ones.
#[async_trait]
pub trait SkillRepository: Send + Sync + std::fmt::Debug {
    /// Which of `ids` exist, in any order.
    async fn existing(&self, ids: &[SkillId]) -> Result<Vec<SkillId>, RepoError>;

    /// Every stored skill, graph and custom.
    async fn graph(&self) -> Result<Vec<GraphNode>, RepoError>;

    /// The skill named `name` (ignoring case), created as a custom skill by `user` when no
    /// skill has that name: never a duplicate.
    async fn find_or_create_custom(&self, name: &str, user: UserId) -> Result<SkillId, RepoError>;
}
