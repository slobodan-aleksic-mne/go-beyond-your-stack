//! `InMemoryUserSkillRepository`.

use async_trait::async_trait;
use backend::domain::{SkillId, UserId, UserSkill, UserSkillInput};
use backend::ports::{RepoError, UserSkillRepository};

use super::Store;

/// Profile skills in memory.
#[derive(Debug, Clone)]
pub struct InMemoryUserSkillRepository(pub Store);

#[async_trait]
impl UserSkillRepository for InMemoryUserSkillRepository {
    async fn list(&self, user: UserId) -> Result<Vec<UserSkill>, RepoError> {
        let tables = self.0.lock();
        let skills: Vec<UserSkill> = tables
            .user_skills
            .iter()
            .filter(|(u, _)| *u == user)
            .map(|(_, skill)| skill.clone())
            .collect();
        Ok(skills)
    }

    async fn add(&self, user: UserId, skills: &[UserSkillInput]) -> Result<(), RepoError> {
        let mut tables = self.0.lock();
        let held = |id| {
            tables
                .user_skills
                .iter()
                .any(|(u, s)| *u == user && s.skill_id == id)
        };
        if skills.iter().any(|input| held(input.skill_id)) {
            return Err(RepoError::Conflict("Your data changed meanwhile.".into()));
        }
        for input in skills {
            let skill = UserSkill {
                skill_id: input.skill_id,
                name: tables.skill_name(input.skill_id),
                level: input.level,
                years: input.years,
            };
            tables.user_skills.push((user, skill));
        }
        Ok(())
    }

    async fn update(
        &self,
        user: UserId,
        skill: SkillId,
        level: u8,
        years: Option<u8>,
    ) -> Result<(), RepoError> {
        let mut tables = self.0.lock();
        let row = tables
            .user_skills
            .iter_mut()
            .find(|(u, s)| *u == user && s.skill_id == skill);
        let (_, stored) = row.ok_or(RepoError::NotFound("skill"))?;
        stored.level = level;
        stored.years = years.unwrap_or(stored.years);
        Ok(())
    }

    async fn remove(&self, user: UserId, skills: &[SkillId]) -> Result<(), RepoError> {
        let mut tables = self.0.lock();
        tables
            .user_skills
            .retain(|(u, s)| *u != user || !skills.contains(&s.skill_id));
        Ok(())
    }
}
