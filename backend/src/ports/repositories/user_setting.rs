//! The user's settings (the typed settings columns of `users`).

use async_trait::async_trait;

use crate::domain::{UserId, UserSettings};
use crate::ports::RepoError;

/// Reads and writes a user's settings.
#[async_trait]
pub trait UserSettingRepository: Send + Sync + std::fmt::Debug {
    /// The user's settings; `NotFound("user")` for an unknown id.
    async fn get(&self, user: UserId) -> Result<UserSettings, RepoError>;

    /// Saves all settings; with `restart_plan` the study plan starts again from today.
    async fn update(
        &self,
        user: UserId,
        settings: &UserSettings,
        restart_plan: bool,
    ) -> Result<(), RepoError>;
}
