//! The skills on a user's profile (`user_skills`).

use async_trait::async_trait;

use crate::domain::{UserId, UserSkill};
use crate::ports::RepoError;

/// Reads and writes profile skills.
#[async_trait]
pub trait UserSkillRepository: Send + Sync + std::fmt::Debug {
    /// The user's skills by name; empty for a user with none (or an unknown user).
    async fn list(&self, user: UserId) -> Result<Vec<UserSkill>, RepoError>;
}
