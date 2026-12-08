//! `PgUserPathRepository`: `user_paths` and `user_path_steps`. A version and its steps are
//! saved in one transaction, checked against the goal's latest version under the user's lock.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

mod steps;

pub(super) use steps::insert_version;

use super::begin_write;
use super::user_goal::own_goal;
use crate::domain::{NewPath, PathDiff, SkillId, UserGoalId, UserId, UserPath, UserPathId};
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

/// The goal's latest version number; a conflict unless it is `expected`.
pub(super) async fn check_version(
    tx: &mut Transaction<'static, Postgres>,
    goal: UserGoalId,
    expected: u32,
) -> Result<i32, RepoError> {
    let latest: Option<i32> = sqlx::query_scalar!(
        "SELECT max(number) FROM user_paths WHERE user_goal_id = $1",
        goal.0
    )
    .fetch_one(&mut **tx)
    .await?;
    let latest = latest.unwrap_or(0);
    if i64::from(latest) != i64::from(expected) {
        return Err(RepoError::Conflict("Your path changed meanwhile.".into()));
    }
    Ok(latest)
}

/// A `user_paths` row.
struct PathRow {
    id: Uuid,
    user_goal_id: Uuid,
    number: i32,
    diff: Json<PathDiff>,
    is_change_seen: bool,
    created_at: DateTime<Utc>,
}

/// A row as a version; a negative number is corrupt data.
fn version(row: PathRow) -> Result<UserPath, RepoError> {
    Ok(UserPath {
        id: UserPathId(row.id),
        goal: UserGoalId(row.user_goal_id),
        number: u32::try_from(row.number).map_err(|e| RepoError::Corrupt(e.to_string()))?,
        diff: row.diff.0,
        is_change_seen: row.is_change_seen,
        created_at: row.created_at,
    })
}

#[async_trait]
impl UserPathRepository for PgUserPathRepository {
    async fn list(&self, goal: UserGoalId) -> Result<Vec<UserPath>, RepoError> {
        let rows = sqlx::query_as!(
            PathRow,
            r#"SELECT id, user_goal_id, number, diff AS "diff: Json<PathDiff>", is_change_seen, created_at
               FROM user_paths WHERE user_goal_id = $1 ORDER BY number"#,
            goal.0
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(version).collect()
    }

    async fn steps(&self, path: UserPathId) -> Result<Vec<SkillId>, RepoError> {
        steps::list(&self.pool, path).await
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
        let row = sqlx::query_as!(
            PathRow,
            r#"SELECT id, user_goal_id, number, diff AS "diff: Json<PathDiff>", is_change_seen, created_at
               FROM user_paths WHERE id = $1"#,
            id.0
        )
        .fetch_one(&mut *tx)
        .await?;
        let saved = version(row)?;
        tx.commit().await?;
        Ok(saved)
    }

    async fn see(&self, user: UserId, path: UserPathId) -> Result<(), RepoError> {
        let found = sqlx::query!(
            "UPDATE user_paths SET is_change_seen = true WHERE id = $1 AND user_id = $2",
            path.0,
            user.0
        )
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

    #[test]
    fn a_negative_version_number_is_corrupt_data() {
        let row = |number| PathRow {
            id: Uuid::nil(),
            user_goal_id: Uuid::nil(),
            number,
            diff: Json(path(SkillId(Uuid::nil())).diff),
            is_change_seen: false,
            created_at: Utc::now(),
        };
        assert_eq!(version(row(2)).unwrap().number, 2);
        assert!(matches!(version(row(-1)), Err(RepoError::Corrupt(_))));
    }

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
