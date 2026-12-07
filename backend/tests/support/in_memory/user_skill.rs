//! `InMemoryUserSkillRepository`.

use async_trait::async_trait;
use backend::domain::{UserId, UserSkill};
use backend::ports::{RepoError, UserSkillRepository};

use super::Store;

/// Profile skills in memory.
#[derive(Debug, Clone)]
pub struct InMemoryUserSkillRepository(pub Store);

#[async_trait]
impl UserSkillRepository for InMemoryUserSkillRepository {
    async fn list(&self, user: UserId) -> Result<Vec<UserSkill>, RepoError> {
        let tables = self.0.lock();
        let mut skills: Vec<UserSkill> = tables
            .user_skills
            .iter()
            .filter(|(u, _)| *u == user)
            .map(|(_, skill)| skill.clone())
            .collect();
        skills.sort_by_key(|skill| skill.name.to_lowercase());
        Ok(skills)
    }
}
