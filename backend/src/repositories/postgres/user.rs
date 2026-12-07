//! `PgUserRepository`: `users`, plus the skills a new profile starts with (`user_skills`).

use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use super::begin_write;
use crate::domain::demo::{ANA, ANA_HOME_STACK, ANA_NAME, ANA_SKILLS};
use crate::domain::{User, UserId, UserSettings, UserSkillInput};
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

/// A `users` row as read.
type UserRow = (Uuid, String, Option<String>);

/// The domain user of a row.
fn user((id, name, home_stack): UserRow) -> User {
    User {
        id: UserId(id),
        name,
        home_stack,
    }
}

/// Inserts a user row with its settings.
async fn insert(
    tx: &mut sqlx::PgConnection,
    user: &User,
    settings: &UserSettings,
) -> Result<(), RepoError> {
    let days: Vec<i16> = settings.study_days.iter().map(|&d| i16::from(d)).collect();
    sqlx::query(
        "INSERT INTO users (id, name, home_stack, ai_assistance, study_hours, study_days)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(user.id.0)
    .bind(&user.name)
    .bind(&user.home_stack)
    .bind(settings.ai_assistance)
    .bind(settings.study_hours)
    .bind(&days)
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
    ) -> Result<(), RepoError> {
        let mut tx = self.pool.begin().await?;
        insert(&mut tx, user, settings).await?;
        let ids: Vec<Uuid> = skills.iter().map(|s| s.skill_id.0).collect();
        let levels: Vec<i16> = skills.iter().map(|s| i16::from(s.level)).collect();
        let years: Vec<i16> = skills.iter().map(|s| i16::from(s.years)).collect();
        sqlx::query(
            "INSERT INTO user_skills (user_id, skill_id, level, years, added_at)
             SELECT $1, skill, level, years, clock_timestamp()
             FROM UNNEST($2::uuid[], $3::smallint[], $4::smallint[]) WITH ORDINALITY
                  AS t(skill, level, years, position)
             ORDER BY position",
        )
        .bind(user.id.0)
        .bind(&ids)
        .bind(&levels)
        .bind(&years)
        .execute(&mut *tx)
        .await?;
        Ok(tx.commit().await?)
    }

    async fn get(&self, id: UserId) -> Result<User, RepoError> {
        let row: Option<UserRow> =
            sqlx::query_as("SELECT id, name, home_stack FROM users WHERE id = $1")
                .bind(id.0)
                .fetch_optional(&self.pool)
                .await?;
        row.map(user).ok_or(RepoError::NotFound("user"))
    }

    async fn list(&self) -> Result<Vec<User>, RepoError> {
        let rows: Vec<UserRow> =
            sqlx::query_as("SELECT id, name, home_stack FROM users ORDER BY created_at, id")
                .fetch_all(&self.pool)
                .await?;
        Ok(rows.into_iter().map(user).collect())
    }

    async fn update(&self, user: &User) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user.id).await?;
        sqlx::query("UPDATE users SET name = $2, home_stack = $3 WHERE id = $1")
            .bind(user.id.0)
            .bind(&user.name)
            .bind(&user.home_stack)
            .execute(&mut *tx)
            .await?;
        Ok(tx.commit().await?)
    }

    async fn reset_demo(&self) -> Result<(), RepoError> {
        let mut tx = self.pool.begin().await?;
        // Deleting cascades to everything Ana owns, so the demo always starts the same way.
        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(ANA.0)
            .execute(&mut *tx)
            .await?;
        let ana = User {
            id: ANA,
            name: ANA_NAME.into(),
            home_stack: Some(ANA_HOME_STACK.into()),
        };
        insert(&mut tx, &ana, &UserSettings::default()).await?;
        let names: Vec<&str> = ANA_SKILLS.iter().map(|s| s.0).collect();
        let levels: Vec<i16> = ANA_SKILLS.iter().map(|s| i16::from(s.1)).collect();
        let years: Vec<i16> = ANA_SKILLS.iter().map(|s| i16::from(s.2)).collect();
        sqlx::query(
            "INSERT INTO user_skills (user_id, skill_id, level, years, added_at)
             SELECT $1, s.id, d.level, d.years, clock_timestamp()
             FROM UNNEST($2::text[], $3::smallint[], $4::smallint[]) WITH ORDINALITY
                  AS d(name, level, years, position)
             JOIN skills s ON lower(s.name) = lower(d.name)
             ORDER BY d.position",
        )
        .bind(ANA.0)
        .bind(&names)
        .bind(&levels)
        .bind(&years)
        .execute(&mut *tx)
        .await?;
        Ok(tx.commit().await?)
    }
}
