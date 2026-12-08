//! The skill graph and custom skills (`skills`, `skill_relations`).

use async_trait::async_trait;

use crate::domain::graph::GraphNode;
use crate::domain::{SkillId, UserId};
use crate::ports::RepoError;

/// Reads skills and stores custom ones.
#[async_trait]
pub trait SkillRepository: Send + Sync + std::fmt::Debug {
    /// The skill graph, with the custom skills `viewer` created (`None`: no custom ones). Nobody
    /// sees another user's.
    async fn graph(&self, viewer: Option<UserId>) -> Result<Vec<GraphNode>, RepoError>;

    /// The shared skill or `user`'s own custom one named `name` (ignoring case), created as
    /// theirs when there is none: never a duplicate.
    async fn find_or_create_custom(&self, name: &str, user: UserId) -> Result<SkillId, RepoError>;
}
