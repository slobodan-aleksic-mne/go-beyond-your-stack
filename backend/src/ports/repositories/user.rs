//! Saved profiles (`users`). Creating one writes its skills and first goal in the same
//! transaction.

use async_trait::async_trait;

use crate::domain::project_skill::GoalStart;
use crate::domain::{User, UserId, UserSettings, UserSkillInput};
use crate::ports::RepoError;

/// Stores users.
#[async_trait]
pub trait UserRepository: Send + Sync + std::fmt::Debug {
    /// Saves a new user, their settings, their skills and their first goal (active), all or
    /// nothing.
    async fn create(
        &self,
        user: &User,
        settings: &UserSettings,
        skills: &[UserSkillInput],
        start: Option<&GoalStart>,
    ) -> Result<(), RepoError>;

    /// One user; `NotFound("user")` for an unknown id.
    async fn get(&self, id: UserId) -> Result<User, RepoError>;

    /// Every saved profile, oldest first.
    async fn list(&self) -> Result<Vec<User>, RepoError>;

    /// Saves a changed name or home stack; `NotFound("user")` for an unknown id.
    async fn update(&self, user: &User) -> Result<(), RepoError>;

    /// Replaces the demo user's profile with the demo data (`domain::demo`).
    async fn reset_demo(&self) -> Result<(), RepoError>;
}
