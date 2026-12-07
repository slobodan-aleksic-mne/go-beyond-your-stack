//! The user's settings (the typed settings columns of `users`).

use async_trait::async_trait;

use crate::domain::{UserId, UserSettings};
use crate::ports::RepoError;

/// Reads and writes a user's settings.
#[async_trait]
pub trait UserSettingRepository: Send + Sync + std::fmt::Debug {
    /// The user's settings; `NotFound("user")` for an unknown id.
    async fn get(&self, user: UserId) -> Result<UserSettings, RepoError>;

    /// The day the study plan started (or last started again).
    async fn plan_start(&self, user: UserId) -> Result<chrono::NaiveDate, RepoError>;

    /// Starts the study plan again from today (UTC), changing nothing else.
    async fn restart_plan(&self, user: UserId) -> Result<(), RepoError>;

    /// Saves all settings; with `restart_plan` the study plan starts again from today.
    async fn update(
        &self,
        user: UserId,
        settings: &UserSettings,
        restart_plan: bool,
    ) -> Result<(), RepoError>;
}
