//! `InMemorySkillCompletionRepository`: no path is ever walked in memory (journey routes are
//! tested through `pg_app`), so no step is done and no level can be set.

use std::collections::HashMap;

use async_trait::async_trait;
use backend::domain::skill_completion::GoalFinish;
use backend::domain::{SkillId, UserId};
use backend::ports::{RepoError, SkillCompletionRepository};

/// Progress in memory: always none.
#[derive(Debug, Clone, Copy, Default)]
pub struct InMemorySkillCompletionRepository;

#[async_trait]
impl SkillCompletionRepository for InMemorySkillCompletionRepository {
    async fn reached(&self, _user: UserId) -> Result<HashMap<SkillId, u8>, RepoError> {
        Ok(HashMap::new())
    }

    async fn levels(&self, _user: UserId) -> Result<HashMap<SkillId, u8>, RepoError> {
        Ok(HashMap::new())
    }

    async fn set_level(&self, _user: UserId, _skill: SkillId, _level: u8) -> Result<(), RepoError> {
        Err(RepoError::NotFound("skill"))
    }

    async fn complete(
        &self,
        _: UserId,
        _: SkillId,
        _: u8,
        _: Option<&GoalFinish>,
    ) -> Result<(), RepoError> {
        Ok(())
    }

    async fn done_since(
        &self,
        _user: UserId,
        _since: chrono::NaiveDate,
    ) -> Result<Vec<SkillId>, RepoError> {
        Ok(Vec::new())
    }

    async fn ticked(&self, _user: UserId, _skill: SkillId) -> Result<Vec<u8>, RepoError> {
        Ok(Vec::new())
    }

    async fn tick(&self, _: UserId, _: SkillId, _: u8, _: bool) -> Result<(), RepoError> {
        Ok(())
    }
}
