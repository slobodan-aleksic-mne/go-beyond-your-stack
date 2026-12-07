//! The skills on a user's profile (`user_skills`).

use async_trait::async_trait;

use crate::domain::{SkillId, UserId, UserSkill, UserSkillInput};
use crate::ports::RepoError;

/// Reads and writes profile skills.
#[async_trait]
pub trait UserSkillRepository: Send + Sync + std::fmt::Debug {
    /// The user's skills in the order they were added; empty for a user with none.
    async fn list(&self, user: UserId) -> Result<Vec<UserSkill>, RepoError>;

    /// Adds skills in the given order, all or nothing; `Conflict` when one is already there.
    async fn add(&self, user: UserId, skills: &[UserSkillInput]) -> Result<(), RepoError>;

    /// Sets a skill's level, and its years when given; `NotFound("skill")` when the user does
    /// not have it.
    async fn update(
        &self,
        user: UserId,
        skill: SkillId,
        level: u8,
        years: Option<u8>,
    ) -> Result<(), RepoError>;

    /// Removes these skills (those the user has), all or nothing.
    async fn remove(&self, user: UserId, skills: &[SkillId]) -> Result<(), RepoError>;
}
