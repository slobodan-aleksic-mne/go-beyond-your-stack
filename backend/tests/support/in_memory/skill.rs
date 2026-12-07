//! `InMemorySkillRepository`.

use async_trait::async_trait;
use backend::domain::SkillId;
use backend::ports::{RepoError, SkillRepository};

use super::Store;

/// The skill graph in memory.
#[derive(Debug, Clone)]
pub struct InMemorySkillRepository(pub Store);

#[async_trait]
impl SkillRepository for InMemorySkillRepository {
    async fn existing(&self, ids: &[SkillId]) -> Result<Vec<SkillId>, RepoError> {
        let tables = self.0.lock();
        let known = tables.skills.iter().map(|(id, _)| *id);
        Ok(known.filter(|id| ids.contains(id)).collect())
    }
}
