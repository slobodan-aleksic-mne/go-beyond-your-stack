//! Writing a path version with its steps, and reading the steps back.

use sqlx::types::Json;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::check_version;
use crate::domain::{NewPath, SkillId, UserGoalId, UserId, UserPathId};
use crate::ports::RepoError;

/// Saves `path` as the goal's next version after `expected`, inside `tx`.
pub(in crate::repositories::postgres) async fn insert_version(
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

/// The skills of the version's steps, in order.
pub(super) async fn list(pool: &PgPool, path: UserPathId) -> Result<Vec<SkillId>, RepoError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT skill_id FROM user_path_steps WHERE user_path_id = $1 ORDER BY position",
    )
    .bind(path.0)
    .fetch_all(pool)
    .await?;
    Ok(ids.into_iter().map(SkillId).collect())
}
