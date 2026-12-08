//! The user's settings (the typed settings columns of `users`).

use async_trait::async_trait;

use crate::domain::{UserId, UserSettings};
use crate::ports::RepoError;

/// When the study plan starts after a save.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanStart {
    /// It keeps its start.
    Keep,
    /// Again from today (UTC).
    Today,
}

/// Reads and writes a user's settings.
#[async_trait]
pub trait UserSettingRepository: Send + Sync + std::fmt::Debug {
    /// The user's settings; `NotFound("user")` for an unknown id.
    async fn get(&self, user: UserId) -> Result<UserSettings, RepoError>;

    /// The day the study plan started (or last started again).
    async fn plan_start(&self, user: UserId) -> Result<chrono::NaiveDate, RepoError>;

    /// Starts the study plan again from today (UTC), changing nothing else.
    async fn restart_plan(&self, user: UserId) -> Result<(), RepoError>;

    /// Saves all settings and starts the study plan as `start` says.
    async fn update(
        &self,
        user: UserId,
        settings: &UserSettings,
        start: PlanStart,
    ) -> Result<(), RepoError>;
}
