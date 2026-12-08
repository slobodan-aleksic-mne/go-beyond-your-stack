//! `UserSettingService`: the AI assistance switch and the study plan (routes 19–20).

use std::sync::Arc;

use crate::domain::{SettingId, SettingValue, UserId, UserSettings};
use crate::ports::{PlanStart, UserSettingRepository};
use crate::services::{ServiceError, ServiceResult};

/// The settings use cases.
#[derive(Debug)]
pub struct UserSettingService {
    settings: Arc<dyn UserSettingRepository>,
}

impl UserSettingService {
    /// A service over the settings repository.
    #[must_use]
    pub fn new(settings: Arc<dyn UserSettingRepository>) -> Self {
        Self { settings }
    }

    /// All of the user's settings; 404 for an unknown user.
    pub async fn list(&self, user: UserId) -> ServiceResult<UserSettings> {
        Ok(self.settings.get(user).await?)
    }

    /// Changes one setting and returns them all; a study setting starts the plan again.
    /// 404 for an unknown user or setting, 422 for a value the setting does not take.
    pub async fn update(
        &self,
        user: UserId,
        setting: &str,
        value: SettingValue,
    ) -> ServiceResult<(SettingId, UserSettings)> {
        let id: SettingId = setting
            .parse()
            .map_err(|_| ServiceError::NotFound("setting"))?;
        let mut settings = self.settings.get(user).await?;
        settings.apply(id, value)?;
        let start = match id {
            SettingId::AiAssistance => PlanStart::Keep,
            SettingId::StudyHours | SettingId::StudyDays => PlanStart::Today,
        };
        self.settings.update(user, &settings, start).await?;
        Ok((id, settings))
    }
}
