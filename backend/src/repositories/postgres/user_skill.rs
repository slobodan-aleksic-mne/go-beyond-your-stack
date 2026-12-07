//! `PgUserSkillRepository`: `user_skills`, with each skill's name.

use async_trait::async_trait;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{begin_write, small};
use crate::domain::{SkillId, SkillMerge, UserId, UserSkill, UserSkillInput};
use crate::ports::{RepoError, UserSkillRepository};

/// Profile skills in Postgres.
#[derive(Debug, Clone)]
pub struct PgUserSkillRepository {
    pool: PgPool,
}

impl PgUserSkillRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserSkillRepository for PgUserSkillRepository {
    async fn list(&self, user: UserId) -> Result<Vec<UserSkill>, RepoError> {
        let rows: Vec<(Uuid, String, i16, i16)> = sqlx::query_as(
            "SELECT s.id, s.name, us.level, us.years FROM user_skills us
             JOIN skills s ON s.id = us.skill_id
             WHERE us.user_id = $1 ORDER BY us.added_at, lower(s.name)",
        )
        .bind(user.0)
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|(id, name, level, years)| {
                Ok(UserSkill {
                    skill_id: SkillId(id),
                    name,
                    level: small(level)?,
                    years: small(years)?,
                })
            })
            .collect()
    }

    async fn add(&self, user: UserId, skills: &[UserSkillInput]) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        let ids: Vec<Uuid> = skills.iter().map(|s| s.skill_id.0).collect();
        let levels: Vec<i16> = skills.iter().map(|s| i16::from(s.level)).collect();
        let years: Vec<i16> = skills.iter().map(|s| i16::from(s.years)).collect();
        // clock_timestamp() moves on per row, so the list keeps the order they were given in.
        sqlx::query(
            "INSERT INTO user_skills (user_id, skill_id, level, years, added_at)
             SELECT $1, skill, level, years, clock_timestamp()
             FROM UNNEST($2::uuid[], $3::smallint[], $4::smallint[]) WITH ORDINALITY
                  AS t(skill, level, years, position)
             ORDER BY position",
        )
        .bind(user.0)
        .bind(&ids)
        .bind(&levels)
        .bind(&years)
        .execute(&mut *tx)
        .await?;
        Ok(tx.commit().await?)
    }

    async fn update(
        &self,
        user: UserId,
        skill: SkillId,
        level: u8,
        years: Option<u8>,
    ) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        let updated = sqlx::query(
            "UPDATE user_skills SET level = $3, years = COALESCE($4, years)
             WHERE user_id = $1 AND skill_id = $2",
        )
        .bind(user.0)
        .bind(skill.0)
        .bind(i16::from(level))
        .bind(years.map(i16::from))
        .execute(&mut *tx)
        .await?;
        if updated.rows_affected() == 0 {
            return Err(RepoError::NotFound("skill"));
        }
        Ok(tx.commit().await?)
    }

    async fn remove(&self, user: UserId, skills: &[SkillId]) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        let ids: Vec<Uuid> = skills.iter().map(|s| s.0).collect();
        sqlx::query("DELETE FROM user_skills WHERE user_id = $1 AND skill_id = ANY($2)")
            .bind(user.0)
            .bind(&ids)
            .execute(&mut *tx)
            .await?;
        Ok(tx.commit().await?)
    }
}

/// Adds `rows` to the profile inside a role's or project's write: a new skill as given, a held
/// one only ever raised (the higher level and the higher years win).
pub(super) async fn merge(
    tx: &mut Transaction<'static, Postgres>,
    user: UserId,
    rows: &[UserSkillInput],
) -> Result<SkillMerge, RepoError> {
    let ids: Vec<Uuid> = rows.iter().map(|s| s.skill_id.0).collect();
    let levels: Vec<i16> = rows.iter().map(|s| i16::from(s.level)).collect();
    let years: Vec<i16> = rows.iter().map(|s| i16::from(s.years)).collect();
    // RETURNING skips conflicting rows the WHERE left alone; xmax = 0 marks an insert.
    let changed: Vec<bool> = sqlx::query_scalar(
        "INSERT INTO user_skills (user_id, skill_id, level, years, added_at)
         SELECT $1, skill, level, years, clock_timestamp()
         FROM UNNEST($2::uuid[], $3::smallint[], $4::smallint[]) WITH ORDINALITY
              AS t(skill, level, years, position)
         ORDER BY position
         ON CONFLICT (user_id, skill_id) DO UPDATE
         SET level = GREATEST(user_skills.level, EXCLUDED.level),
             years = GREATEST(user_skills.years, EXCLUDED.years)
         WHERE EXCLUDED.level > user_skills.level OR EXCLUDED.years > user_skills.years
         RETURNING xmax = 0",
    )
    .bind(user.0)
    .bind(&ids)
    .bind(&levels)
    .bind(&years)
    .fetch_all(&mut **tx)
    .await?;
    let added = changed.iter().filter(|inserted| **inserted).count();
    Ok(SkillMerge {
        added,
        updated: changed.len() - added,
    })
}
