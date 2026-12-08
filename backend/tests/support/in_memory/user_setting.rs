//! `InMemoryUserSettingRepository`.

use async_trait::async_trait;
use backend::domain::{UserId, UserSettings};
use backend::ports::{PlanStart, RepoError, UserSettingRepository};

use super::Store;

/// Settings in memory (the plan start is not kept).
#[derive(Debug, Clone)]
pub struct InMemoryUserSettingRepository(pub Store);

#[async_trait]
impl UserSettingRepository for InMemoryUserSettingRepository {
    async fn get(&self, user: UserId) -> Result<UserSettings, RepoError> {
        let tables = self.0.lock();
        let row = tables.users.iter().find(|(u, _)| u.id == user);
        row.map(|(_, settings)| settings.clone())
            .ok_or(RepoError::NotFound("user"))
    }

    async fn plan_start(&self, _user: UserId) -> Result<chrono::NaiveDate, RepoError> {
        Ok(chrono::Utc::now().date_naive())
    }

    async fn restart_plan(&self, user: UserId) -> Result<(), RepoError> {
        self.get(user).await.map(|_| ())
    }

    async fn update(
        &self,
        user: UserId,
        settings: &UserSettings,
        _start: PlanStart,
    ) -> Result<(), RepoError> {
        let mut tables = self.0.lock();
        let row = tables.users.iter_mut().find(|(u, _)| u.id == user);
        let (_, stored) = row.ok_or(RepoError::NotFound("user"))?;
        *stored = settings.clone();
        Ok(())
    }
}
