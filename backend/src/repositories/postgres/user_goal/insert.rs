//! A new user's first goal, written inside the transaction that creates the user.

use sqlx::PgConnection;

use crate::domain::{NewGoal, UserGoalId, UserId};
use crate::ports::RepoError;

/// Inserts `goal` as `user`'s active goal inside `tx`.
pub(in crate::repositories::postgres) async fn insert_goal(
    tx: &mut PgConnection,
    user: UserId,
    goal: &NewGoal,
) -> Result<(), RepoError> {
    sqlx::query(
        "INSERT INTO user_goals (id, user_id, kind, title, stack_id, role_title, description)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(UserGoalId::new().0)
    .bind(user.0)
    .bind(goal.kind.as_str())
    .bind(&goal.title)
    .bind(&goal.stack)
    .bind(&goal.role)
    .bind(&goal.description)
    .execute(tx)
    .await?;
    Ok(())
}
