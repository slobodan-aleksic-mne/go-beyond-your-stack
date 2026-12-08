//! `InMemorySkillRepository`.

use async_trait::async_trait;
use backend::domain::graph::GraphNode;
use backend::domain::{SkillId, SkillKind, SkillSource, UserId};
use backend::ports::{RepoError, SkillRepository};

use super::Store;

/// The skill graph in memory, with each user's custom skills.
#[derive(Debug, Clone)]
pub struct InMemorySkillRepository(pub Store);

#[async_trait]
impl SkillRepository for InMemorySkillRepository {
    async fn graph(&self, viewer: Option<UserId>) -> Result<Vec<GraphNode>, RepoError> {
        let tables = self.0.lock();
        let seen = |node: &&GraphNode| {
            let creator = tables.creators.iter().find(|(id, _)| *id == node.id);
            creator.is_none_or(|(_, creator)| Some(*creator) == viewer)
        };
        Ok(tables.skills.iter().filter(seen).cloned().collect())
    }

    async fn find_or_create_custom(&self, name: &str, user: UserId) -> Result<SkillId, RepoError> {
        let seen = self.graph(Some(user)).await?;
        let same = |node: &&GraphNode| node.name.to_lowercase() == name.to_lowercase();
        if let Some(node) = seen.iter().find(same) {
            return Ok(node.id);
        }
        let mut tables = self.0.lock();
        let id = SkillId::new_custom();
        tables.creators.push((id, user));
        tables.skills.push(GraphNode {
            id,
            name: name.into(),
            kind: SkillKind::Skill,
            parent: None,
            source: SkillSource::Custom,
        });
        Ok(id)
    }
}
