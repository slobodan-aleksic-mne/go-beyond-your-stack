//! `PgUserRepository`: `users`, plus the skills a new profile starts with (`user_skills`).

use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use super::{begin_timed, begin_write};

mod demo;

use super::session::open_in;
use super::user_goal::insert_goal;
use super::user_setting::minutes_column;
use crate::domain::project_skill::GoalStart;
use crate::domain::{SessionToken, User, UserId, UserSettings, UserSkillInput};
use crate::ports::{RepoError, UserRepository};

/// Users in Postgres.
#[derive(Debug, Clone)]
pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// A `users` row.
pub(super) struct UserRow {
    pub(super) id: Uuid,
    pub(super) name: String,
    pub(super) home_stack: Option<String>,
}

impl From<UserRow> for User {
    fn from(row: UserRow) -> Self {
        Self {
            id: UserId(row.id),
            name: row.name,
            home_stack: row.home_stack,
        }
    }
}

/// Inserts a user row with its settings.
async fn insert(
    tx: &mut sqlx::PgConnection,
    user: &User,
    settings: &UserSettings,
) -> Result<(), RepoError> {
    let days: Vec<i16> = settings.study_days.iter().map(|&d| i16::from(d)).collect();
    sqlx::query!(
        "INSERT INTO users (id, name, home_stack, ai_assistance, study_hours, study_days)
         VALUES ($1, $2, $3, $4, $5::int / 60.0, $6)",
        user.id.0,
        &user.name,
        user.home_stack.as_deref(),
        settings.ai_assistance,
        minutes_column(settings.study_hours),
        &days
    )
    .execute(tx)
    .await?;
    Ok(())
}

#[async_trait]
impl UserRepository for PgUserRepository {
    async fn create(
        &self,
        user: &User,
        settings: &UserSettings,
        skills: &[UserSkillInput],
        start: Option<&GoalStart>,
        token: &SessionToken,
    ) -> Result<(), RepoError> {
        let mut tx = begin_timed(&self.pool).await?;
        insert(&mut tx, user, settings).await?;
        let ids: Vec<Uuid> = skills.iter().map(|s| s.skill_id.0).collect();
        let levels: Vec<i16> = skills.iter().map(|s| i16::from(s.level)).collect();
        let years: Vec<i16> = skills.iter().map(|s| i16::from(s.years)).collect();
        sqlx::query!(
            "INSERT INTO user_skills (user_id, skill_id, level, years, added_at)
             SELECT $1, skill, level, years, now() + position * interval '1 microsecond'
             FROM UNNEST($2::uuid[], $3::smallint[], $4::smallint[]) WITH ORDINALITY
                  AS t(skill, level, years, position)
             ORDER BY position",
            user.id.0,
            &ids,
            &levels,
            &years
        )
        .execute(&mut *tx)
        .await?;
        if let Some(start) = start {
            insert_goal(&mut tx, user.id, start).await?;
        }
        open_in(&mut tx, token, user.id).await?;
        Ok(tx.commit().await?)
    }

    async fn get(&self, id: UserId) -> Result<User, RepoError> {
        let row = sqlx::query_as!(
            UserRow,
            "SELECT id, name, home_stack FROM users WHERE id = $1",
            id.0
        )
        .fetch_optional(&self.pool)
        .await?;
        row.map(User::from).ok_or(RepoError::NotFound("user"))
    }

    async fn update(&self, user: &User) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user.id).await?;
        sqlx::query!(
            "UPDATE users SET name = $2, home_stack = $3 WHERE id = $1",
            user.id.0,
            &user.name,
            user.home_stack.as_deref()
        )
        .execute(&mut *tx)
        .await?;
        Ok(tx.commit().await?)
    }

    async fn reset_demo(&self) -> Result<(), RepoError> {
        demo::reset(&self.pool).await
    }
}
