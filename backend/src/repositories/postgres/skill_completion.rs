//! `PgSkillCompletionRepository`: `skill_completions` and `skill_checklist_items`.

use std::collections::HashMap;

use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::PgPool;
use uuid::Uuid;

use super::begin_write;
use crate::domain::{SkillId, UserId};
use crate::ports::{RepoError, SkillCompletionRepository};

/// Progress in Postgres.
#[derive(Debug, Clone)]
pub struct PgSkillCompletionRepository {
    pool: PgPool,
}

impl PgSkillCompletionRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// A stored level or item as a small number; anything else is corrupt data.
fn small(value: i16) -> Result<u8, RepoError> {
    u8::try_from(value).map_err(|e| RepoError::Corrupt(e.to_string()))
}

#[async_trait]
impl SkillCompletionRepository for PgSkillCompletionRepository {
    async fn reached(&self, user: UserId) -> Result<HashMap<SkillId, u8>, RepoError> {
        let rows: Vec<(Uuid, i16)> = sqlx::query_as(
            "SELECT skill_id, level_reached FROM skill_completions WHERE user_id = $1",
        )
        .bind(user.0)
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|(skill, level)| Ok((SkillId(skill), small(level)?)))
            .collect()
    }

    async fn levels(&self, user: UserId) -> Result<HashMap<SkillId, u8>, RepoError> {
        let rows: Vec<(Uuid, i16)> = sqlx::query_as(
            "SELECT skill_id, level_set FROM skill_completions
             WHERE user_id = $1 AND level_set IS NOT NULL",
        )
        .bind(user.0)
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|(skill, level)| Ok((SkillId(skill), small(level)?)))
            .collect()
    }

    async fn set_level(&self, user: UserId, skill: SkillId, level: u8) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        let updated = sqlx::query(
            "UPDATE skill_completions SET level_set = $3
             WHERE user_id = $1 AND skill_id = $2 AND done_at IS NOT NULL",
        )
        .bind(user.0)
        .bind(skill.0)
        .bind(i16::from(level))
        .execute(&mut *tx)
        .await?
        .rows_affected();
        // Nothing to commit when no finished step matched: dropping the transaction ends it.
        if updated == 0 {
            return Err(RepoError::NotFound("skill"));
        }
        tx.commit().await?;
        Ok(())
    }

    async fn complete(&self, user: UserId, skill: SkillId, level: u8) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        sqlx::query(
            "INSERT INTO skill_completions (user_id, skill_id, level_reached, done_at)
             VALUES ($1, $2, $3, now())
             ON CONFLICT (user_id, skill_id) DO UPDATE
             SET level_reached = GREATEST(skill_completions.level_reached, EXCLUDED.level_reached),
                 done_at = COALESCE(skill_completions.done_at, EXCLUDED.done_at)",
        )
        .bind(user.0)
        .bind(skill.0)
        .bind(i16::from(level))
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    async fn done_since(&self, user: UserId, since: NaiveDate) -> Result<Vec<SkillId>, RepoError> {
        let rows: Vec<Uuid> = sqlx::query_scalar(
            "SELECT skill_id FROM skill_completions WHERE user_id = $1 AND (done_at AT TIME ZONE 'UTC')::date >= $2",
        )
        .bind(user.0)
        .bind(since)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(SkillId).collect())
    }

    async fn ticked(&self, user: UserId, skill: SkillId) -> Result<Vec<u8>, RepoError> {
        let rows: Vec<i16> = sqlx::query_scalar(
            "SELECT item FROM skill_checklist_items WHERE user_id = $1 AND skill_id = $2 ORDER BY item",
        )
        .bind(user.0)
        .bind(skill.0)
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(small).collect()
    }

    async fn tick(
        &self,
        user: UserId,
        skill: SkillId,
        item: u8,
        done: bool,
    ) -> Result<(), RepoError> {
        let query = if done {
            "INSERT INTO skill_checklist_items (user_id, skill_id, item) VALUES ($1, $2, $3)
             ON CONFLICT DO NOTHING"
        } else {
            "DELETE FROM skill_checklist_items WHERE user_id = $1 AND skill_id = $2 AND item = $3"
        };
        let mut tx = begin_write(&self.pool, user).await?;
        sqlx::query(query)
            .bind(user.0)
            .bind(skill.0)
            .bind(i16::from(item))
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::postgres::testing::journey;

    #[sqlx::test]
    async fn levels_only_rise_and_items_tick_and_untick(pool: PgPool) {
        let (user, _, skill) = journey(&pool).await;
        let repo = PgSkillCompletionRepository::new(pool);
        repo.complete(user, skill, 4).await.unwrap();
        repo.complete(user, skill, 2).await.unwrap();
        assert_eq!(repo.reached(user).await.unwrap()[&skill], 4);
        for item in [2, 0, 2] {
            repo.tick(user, skill, item, true).await.unwrap();
        }
        assert_eq!(repo.ticked(user, skill).await.unwrap(), [0, 2]);
        repo.tick(user, skill, 2, false).await.unwrap();
        assert_eq!(repo.ticked(user, skill).await.unwrap(), [0]);
        assert_eq!(
            small(-1).map_err(|e| matches!(e, RepoError::Corrupt(_))),
            Err(true)
        );
    }
}
