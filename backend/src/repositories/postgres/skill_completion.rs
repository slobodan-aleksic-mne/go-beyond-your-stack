//! `PgSkillCompletionRepository`: `skill_completions` and `skill_checklist_items`.

use std::collections::HashMap;

use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::PgPool;
use uuid::Uuid;

use super::user_goal::finish;
use super::{begin_write, small};
use crate::domain::skill_completion::GoalFinish;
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

#[async_trait]
impl SkillCompletionRepository for PgSkillCompletionRepository {
    async fn reached(&self, user: UserId) -> Result<HashMap<SkillId, u8>, RepoError> {
        let rows = sqlx::query!(
            "SELECT skill_id, level_reached FROM skill_completions WHERE user_id = $1",
            user.0
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|row| Ok((SkillId(row.skill_id), small(row.level_reached)?)))
            .collect()
    }

    async fn levels(&self, user: UserId) -> Result<HashMap<SkillId, u8>, RepoError> {
        let rows = sqlx::query!(
            r#"SELECT skill_id, level_set AS "level_set!" FROM skill_completions
               WHERE user_id = $1 AND level_set IS NOT NULL"#,
            user.0
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|row| Ok((SkillId(row.skill_id), small(row.level_set)?)))
            .collect()
    }

    async fn set_level(&self, user: UserId, skill: SkillId, level: u8) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        let updated = sqlx::query!(
            "UPDATE skill_completions SET level_set = $3
             WHERE user_id = $1 AND skill_id = $2 AND done_at IS NOT NULL",
            user.0,
            skill.0,
            i16::from(level)
        )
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

    async fn complete(
        &self,
        user: UserId,
        skill: SkillId,
        level: u8,
        end: Option<&GoalFinish>,
    ) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        sqlx::query!(
            "INSERT INTO skill_completions (user_id, skill_id, level_reached, done_at)
             VALUES ($1, $2, $3, now())
             ON CONFLICT (user_id, skill_id) DO UPDATE
             SET level_reached = GREATEST(skill_completions.level_reached, EXCLUDED.level_reached),
                 done_at = COALESCE(skill_completions.done_at, EXCLUDED.done_at)",
            user.0,
            skill.0,
            i16::from(level)
        )
        .execute(&mut *tx)
        .await?;
        if let Some(end) = end {
            finish(&mut tx, user, end).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    async fn done_since(&self, user: UserId, since: NaiveDate) -> Result<Vec<SkillId>, RepoError> {
        let rows: Vec<Uuid> = sqlx::query_scalar!(
            "SELECT skill_id FROM skill_completions
             WHERE user_id = $1 AND (done_at AT TIME ZONE 'UTC')::date >= $2",
            user.0,
            since
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(SkillId).collect())
    }

    async fn ticked(&self, user: UserId, skill: SkillId) -> Result<Vec<u8>, RepoError> {
        let rows: Vec<i16> = sqlx::query_scalar!(
            "SELECT item FROM skill_checklist_items
             WHERE user_id = $1 AND skill_id = $2 ORDER BY item",
            user.0,
            skill.0
        )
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
        let mut tx = begin_write(&self.pool, user).await?;
        let item = i16::from(item);
        let query = if done {
            sqlx::query!(
                "INSERT INTO skill_checklist_items (user_id, skill_id, item) VALUES ($1, $2, $3)
                 ON CONFLICT DO NOTHING",
                user.0,
                skill.0,
                item
            )
        } else {
            sqlx::query!(
                "DELETE FROM skill_checklist_items
                 WHERE user_id = $1 AND skill_id = $2 AND item = $3",
                user.0,
                skill.0,
                item
            )
        };
        query.execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Span, UserProject, UserProjectId};
    use crate::ports::UserGoalRepository;
    use crate::repositories::postgres::PgUserGoalRepository;
    use crate::repositories::postgres::testing::journey;

    #[sqlx::test]
    async fn levels_only_rise_and_items_tick_and_untick(pool: PgPool) {
        let (user, _, skill) = journey(&pool).await;
        let repo = PgSkillCompletionRepository::new(pool);
        repo.complete(user, skill, 4, None).await.unwrap();
        repo.complete(user, skill, 2, None).await.unwrap();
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

    #[sqlx::test]
    async fn the_last_step_and_the_goals_end_are_saved_together_or_not_at_all(pool: PgPool) {
        let (user, goal, skill) = journey(&pool).await;
        let repo = PgSkillCompletionRepository::new(pool.clone());
        let goals = PgUserGoalRepository::new(pool);
        let end = |skills| GoalFinish {
            goal,
            project: Some(UserProject {
                id: UserProjectId::new(),
                role: None,
                name: "Chat app".into(),
                summary: String::new(),
                span: Span {
                    start: 2026,
                    end: Some(2026),
                },
                skills,
            }),
        };
        let broken = end(vec![SkillId(Uuid::nil())]);
        let failed = repo.complete(user, skill, 3, Some(&broken)).await;
        assert!(failed.is_err(), "the project links an unknown skill");
        assert!(repo.reached(user).await.unwrap().is_empty(), "rolled back");
        assert_eq!(goals.list(user).await.unwrap()[0].finished_at, None);
        let good = end(vec![skill]);
        repo.complete(user, skill, 3, Some(&good)).await.unwrap();
        assert_eq!(repo.reached(user).await.unwrap()[&skill], 3);
        assert!(goals.list(user).await.unwrap()[0].finished_at.is_some());
    }
}
