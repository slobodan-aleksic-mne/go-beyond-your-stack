//! The check every goal write starts with, inside its transaction.

use sqlx::{Postgres, Transaction};

use crate::domain::{UserGoalId, UserId};
use crate::ports::RepoError;

/// Checks inside `tx` that `goal` is `user`'s (`NotFound` otherwise) and still active (a
/// conflict when a goal switch came first).
pub(in crate::repositories::postgres) async fn own_goal(
    tx: &mut Transaction<'static, Postgres>,
    user: UserId,
    goal: UserGoalId,
) -> Result<(), RepoError> {
    let active: bool =
        sqlx::query_scalar("SELECT active FROM user_goals WHERE id = $1 AND user_id = $2")
            .bind(goal.0)
            .bind(user.0)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or(RepoError::NotFound("goal"))?;
    active
        .then_some(())
        .ok_or_else(|| RepoError::Conflict("Your goal changed meanwhile.".into()))
}
