//! `InMemorySkillRepository`.

use async_trait::async_trait;
use backend::domain::graph::GraphNode;
use backend::domain::{SkillId, SkillKind, SkillSource, UserId};
use backend::ports::{RepoError, SkillRepository};

use super::Store;

/// The skill graph in memory, with custom skills added by name.
#[derive(Debug, Clone)]
pub struct InMemorySkillRepository(pub Store);

#[async_trait]
impl SkillRepository for InMemorySkillRepository {
    async fn existing(&self, ids: &[SkillId]) -> Result<Vec<SkillId>, RepoError> {
        let tables = self.0.lock();
        let known = tables.skills.iter().map(|node| node.id);
        Ok(known.filter(|id| ids.contains(id)).collect())
    }

    async fn graph(&self) -> Result<Vec<GraphNode>, RepoError> {
        Ok(self.0.lock().skills.clone())
    }

    async fn find_or_create_custom(&self, name: &str, _user: UserId) -> Result<SkillId, RepoError> {
        let mut tables = self.0.lock();
        let same = |node: &&GraphNode| node.name.to_lowercase() == name.to_lowercase();
        if let Some(node) = tables.skills.iter().find(same) {
            return Ok(node.id);
        }
        let id = SkillId::new_custom();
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
