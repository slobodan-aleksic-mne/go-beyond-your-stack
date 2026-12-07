//! `PgUserSkillRepository`: `user_skills`, with each skill's name.

use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use super::small;
use crate::domain::{SkillId, UserId, UserSkill};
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
             WHERE us.user_id = $1 ORDER BY lower(s.name)",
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
}
