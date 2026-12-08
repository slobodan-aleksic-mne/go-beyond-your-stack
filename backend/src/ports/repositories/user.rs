//! Saved profiles (`users`). Creating one writes its skills and first goal in the same
//! transaction.

use async_trait::async_trait;

use crate::domain::project_skill::GoalStart;
use crate::domain::{SessionToken, User, UserId, UserSettings, UserSkillInput};
use crate::ports::RepoError;

/// Stores users.
#[async_trait]
pub trait UserRepository: Send + Sync + std::fmt::Debug {
    /// Saves a new user, their settings, their skills and their first goal (active), and signs
    /// the browser holding `token` in as them, all or nothing: no profile is ever without its
    /// browser.
    async fn create(
        &self,
        user: &User,
        settings: &UserSettings,
        skills: &[UserSkillInput],
        start: Option<&GoalStart>,
        token: &SessionToken,
    ) -> Result<(), RepoError>;

    /// One user; `NotFound("user")` for an unknown id.
    async fn get(&self, id: UserId) -> Result<User, RepoError>;

    /// Saves a changed name or home stack; `NotFound("user")` for an unknown id.
    async fn update(&self, user: &User) -> Result<(), RepoError>;

    /// Replaces the demo user's profile with the demo data (`domain::demo`).
    async fn reset_demo(&self) -> Result<(), RepoError>;
}
