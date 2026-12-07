//! `PgUserPathRepository`: `user_paths` and `user_path_steps`. A version and its steps are
//! saved in one transaction, checked against the goal's latest version under the user's lock.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::begin_write;
use super::user_goal::own_goal;
use crate::domain::{NewPath, PathDiff, UserGoalId, UserId, UserPath, UserPathId};
use crate::ports::{RepoError, UserPathRepository};

/// Paths in Postgres.
#[derive(Debug, Clone)]
pub struct PgUserPathRepository {
    pool: PgPool,
}

impl PgUserPathRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Saves `path` as the goal's next version inside `tx`, which holds the user's lock; a
/// version other than `expected` saved meanwhile is a conflict.
/// The goal's latest version number; a conflict unless it is `expected`.
pub(super) async fn check_version(
    tx: &mut Transaction<'static, Postgres>,
    goal: UserGoalId,
    expected: u32,
) -> Result<i32, RepoError> {
    let latest: Option<i32> =
        sqlx::query_scalar("SELECT max(number) FROM user_paths WHERE user_goal_id = $1")
            .bind(goal.0)
            .fetch_one(&mut **tx)
            .await?;
    let latest = latest.unwrap_or(0);
    if i64::from(latest) != i64::from(expected) {
        return Err(RepoError::Conflict("Your path changed meanwhile.".into()));
    }
    Ok(latest)
}

pub(super) async fn insert_version(
    tx: &mut Transaction<'static, Postgres>,
    user: UserId,
    goal: UserGoalId,
    path: &NewPath,
    expected: u32,
) -> Result<UserPathId, RepoError> {
    let latest = check_version(tx, goal, expected).await?;
    let id = UserPathId::new();
    sqlx::query(
        "INSERT INTO user_paths (id, user_id, user_goal_id, number, reason, order_source, diff)
         VALUES ($1, $2, $3, $4, $5, 'graph', $6)",
    )
    .bind(id.0)
    .bind(user.0)
    .bind(goal.0)
    .bind(latest + 1)
    .bind(&path.reason)
    .bind(Json(&path.diff))
    .execute(&mut **tx)
    .await?;
    let steps = &path.steps;
    sqlx::query(
        "INSERT INTO user_path_steps (user_path_id, position, skill_id, target_level, tier, hours, why)
         SELECT $1, position::smallint, skill, target, tier, hours, why
         FROM UNNEST($2::uuid[], $3::smallint[], $4::smallint[], $5::numeric[], $6::text[])
              WITH ORDINALITY AS s(skill, target, tier, hours, why, position)",
    )
    .bind(id.0)
    .bind(steps.iter().map(|s| s.skill_id.0).collect::<Vec<_>>())
    .bind(steps.iter().map(|s| i16::from(s.target)).collect::<Vec<_>>())
    .bind(steps.iter().map(|s| i16::from(s.tier)).collect::<Vec<_>>())
    .bind(steps.iter().map(|s| f64::from(s.hours)).collect::<Vec<_>>())
    .bind(steps.iter().map(|s| s.why.as_str()).collect::<Vec<_>>())
    .execute(&mut **tx)
    .await?;
    Ok(id)
}

/// A `user_paths` row.
type PathRow = (Uuid, Uuid, i32, Json<PathDiff>, bool, DateTime<Utc>);

/// A row as a version.
fn version((id, goal, number, Json(diff), is_change_seen, created_at): PathRow) -> UserPath {
    UserPath {
        id: UserPathId(id),
        goal: UserGoalId(goal),
        number: u32::try_from(number).unwrap_or(0),
        diff,
        is_change_seen,
        created_at,
    }
}

#[async_trait]
impl UserPathRepository for PgUserPathRepository {
    async fn list(&self, goal: UserGoalId) -> Result<Vec<UserPath>, RepoError> {
        let rows: Vec<PathRow> = sqlx::query_as(
            "SELECT id, user_goal_id, number, diff, is_change_seen, created_at FROM user_paths
             WHERE user_goal_id = $1 ORDER BY number",
        )
        .bind(goal.0)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(version).collect())
    }

    async fn create(
        &self,
        user: UserId,
        goal: UserGoalId,
        path: &NewPath,
    ) -> Result<UserPath, RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        own_goal(&mut tx, user, goal).await?;
        let id = insert_version(&mut tx, user, goal, path, 0).await?;
        let row: PathRow = sqlx::query_as(
            "SELECT id, user_goal_id, number, diff, is_change_seen, created_at FROM user_paths WHERE id = $1",
        )
        .bind(id.0)
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(version(row))
    }

    async fn see(&self, user: UserId, path: UserPathId) -> Result<(), RepoError> {
        let found = sqlx::query(
            "UPDATE user_paths SET is_change_seen = true WHERE id = $1 AND user_id = $2",
        )
        .bind(path.0)
        .bind(user.0)
        .execute(&self.pool)
        .await?;
        if found.rows_affected() == 0 {
            return Err(RepoError::NotFound("path"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::postgres::testing::{journey, path};

    #[sqlx::test]
    async fn the_first_version_is_saved_once_and_its_change_can_be_seen(pool: PgPool) {
        let (user, goal, skill) = journey(&pool).await;
        let repo = PgUserPathRepository::new(pool);
        let first = repo.create(user, goal, &path(skill)).await.unwrap();
        assert_eq!((first.number, first.is_change_seen), (1, false));
        let again = repo.create(user, goal, &path(skill)).await;
        assert!(matches!(again, Err(RepoError::Conflict(_))));
        repo.see(user, first.id).await.unwrap();
        repo.see(user, first.id).await.unwrap();
        let list = repo.list(goal).await.unwrap();
        assert_eq!((list.len(), list[0].is_change_seen), (1, true));
        assert_eq!(list[0].diff.names, "Ecto");
        let stranger = repo.create(UserId::new(), goal, &path(skill)).await;
        assert!(
            matches!(stranger, Err(RepoError::NotFound(_))),
            "another user's goal"
        );
        let other = repo.see(UserId::new(), first.id).await;
        assert!(matches!(other, Err(RepoError::NotFound("path"))));
    }
}
