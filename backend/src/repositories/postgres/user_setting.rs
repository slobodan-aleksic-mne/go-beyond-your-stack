//! `PgUserSettingRepository`: the settings columns of `users`.

use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::PgPool;

use super::{begin_write, small};
use crate::domain::{UserId, UserSettings};
use crate::ports::{RepoError, UserSettingRepository};

/// Settings in Postgres.
#[derive(Debug, Clone)]
pub struct PgUserSettingRepository {
    pool: PgPool,
}

impl PgUserSettingRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserSettingRepository for PgUserSettingRepository {
    async fn get(&self, user: UserId) -> Result<UserSettings, RepoError> {
        let row: Option<(bool, f32, Vec<i16>)> = sqlx::query_as(
            "SELECT ai_assistance, study_hours, study_days FROM users WHERE id = $1",
        )
        .bind(user.0)
        .fetch_optional(&self.pool)
        .await?;
        let (ai_assistance, study_hours, days) = row.ok_or(RepoError::NotFound("user"))?;
        let study_days = days.into_iter().map(small).collect::<Result<_, _>>()?;
        Ok(UserSettings {
            ai_assistance,
            study_hours,
            study_days,
        })
    }

    async fn plan_start(&self, user: UserId) -> Result<NaiveDate, RepoError> {
        let day: Option<NaiveDate> =
            sqlx::query_scalar("SELECT plan_started_on FROM users WHERE id = $1")
                .bind(user.0)
                .fetch_optional(&self.pool)
                .await?;
        day.ok_or(RepoError::NotFound("user"))
    }

    async fn restart_plan(&self, user: UserId) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        sqlx::query(
            "UPDATE users SET plan_started_on = (now() AT TIME ZONE 'UTC')::date WHERE id = $1",
        )
        .bind(user.0)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    async fn update(
        &self,
        user: UserId,
        settings: &UserSettings,
        restart_plan: bool,
    ) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        let days: Vec<i16> = settings.study_days.iter().map(|&d| i16::from(d)).collect();
        sqlx::query(
            "UPDATE users SET ai_assistance = $2, study_hours = $3, study_days = $4,
                 plan_started_on = CASE WHEN $5 THEN (now() AT TIME ZONE 'UTC')::date ELSE plan_started_on END
             WHERE id = $1",
        )
        .bind(user.0)
        .bind(settings.ai_assistance)
        .bind(settings.study_hours)
        .bind(&days)
        .bind(restart_plan)
        .execute(&mut *tx)
        .await?;
        Ok(tx.commit().await?)
    }
}
