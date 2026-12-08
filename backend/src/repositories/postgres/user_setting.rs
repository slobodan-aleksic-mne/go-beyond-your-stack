//! `PgUserSettingRepository`: the settings columns of `users`.

use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::PgPool;

use super::{begin_write, small};
use crate::domain::{StudyTime, UserId, UserSettings};
use crate::ports::{PlanStart, RepoError, UserSettingRepository};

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

/// Stored minutes as study time; negative ones are corrupt data.
fn study_time(minutes: i32) -> Result<StudyTime, RepoError> {
    (u32::try_from(minutes).map(StudyTime::from_minutes))
        .map_err(|e| RepoError::Corrupt(e.to_string()))
}

/// Study time as the minutes a query binds.
pub(super) fn minutes_column(time: StudyTime) -> i32 {
    i32::try_from(time.minutes()).unwrap_or(i32::MAX)
}

#[async_trait]
impl UserSettingRepository for PgUserSettingRepository {
    async fn get(&self, user: UserId) -> Result<UserSettings, RepoError> {
        let row = sqlx::query!(
            r#"SELECT ai_assistance, (study_hours * 60)::int AS "study_minutes!", study_days
             FROM users WHERE id = $1"#,
            user.0
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(RepoError::NotFound("user"))?;
        let study_days = (row.study_days.into_iter())
            .map(small)
            .collect::<Result<_, _>>()?;
        Ok(UserSettings {
            ai_assistance: row.ai_assistance,
            study_hours: study_time(row.study_minutes)?,
            study_days,
        })
    }

    async fn plan_start(&self, user: UserId) -> Result<NaiveDate, RepoError> {
        let day: Option<NaiveDate> =
            sqlx::query_scalar!("SELECT plan_started_on FROM users WHERE id = $1", user.0)
                .fetch_optional(&self.pool)
                .await?;
        day.ok_or(RepoError::NotFound("user"))
    }

    async fn restart_plan(&self, user: UserId) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        sqlx::query!(
            "UPDATE users SET plan_started_on = (now() AT TIME ZONE 'UTC')::date WHERE id = $1",
            user.0
        )
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    async fn update(
        &self,
        user: UserId,
        settings: &UserSettings,
        start: PlanStart,
    ) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        let days: Vec<i16> = settings.study_days.iter().map(|&d| i16::from(d)).collect();
        sqlx::query!(
            "UPDATE users SET ai_assistance = $2, study_hours = $3::int / 60.0, study_days = $4,
                 plan_started_on = CASE WHEN $5 THEN (now() AT TIME ZONE 'UTC')::date ELSE plan_started_on END
             WHERE id = $1",
            user.0,
            settings.ai_assistance,
            minutes_column(settings.study_hours),
            &days,
            start == PlanStart::Today
        )
        .execute(&mut *tx)
        .await?;
        Ok(tx.commit().await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn study_time_is_stored_in_minutes() {
        let time = StudyTime::from_minutes(90);
        assert_eq!(study_time(minutes_column(time)).unwrap(), time);
        assert!(matches!(study_time(-1), Err(RepoError::Corrupt(_))));
    }
}
