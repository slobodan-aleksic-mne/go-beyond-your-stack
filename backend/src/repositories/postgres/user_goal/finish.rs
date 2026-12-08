//! Finishing a goal: its time and, for a role or project goal, the project that joins the
//! profile, in one transaction.

use sqlx::{PgPool, Postgres, Transaction};

use crate::domain::{UserGoalId, UserId, UserProject};
use crate::ports::{RepoError, Save};
use crate::repositories::postgres::begin_write;
use crate::repositories::postgres::user_project::upsert;

/// Finishes the goal in its own transaction.
pub(super) async fn finish(
    pool: &PgPool,
    user: UserId,
    goal: UserGoalId,
    project: Option<&UserProject>,
) -> Result<(), RepoError> {
    let mut tx = begin_write(pool, user).await?;
    finish_in(&mut tx, user, goal, project).await?;
    Ok(tx.commit().await?)
}

/// Marks the goal finished now and stores `project`, inside `tx`. A goal already finished keeps its time and
/// its project: of two requests at once, the user's lock lets the second one see the first's.
pub(in crate::repositories::postgres) async fn finish_in(
    tx: &mut Transaction<'static, Postgres>,
    user: UserId,
    goal: UserGoalId,
    project: Option<&UserProject>,
) -> Result<(), RepoError> {
    let finished = sqlx::query!(
        "UPDATE user_goals SET finished_at = now()
         WHERE id = $1 AND user_id = $2 AND finished_at IS NULL",
        goal.0,
        user.0
    )
    .execute(&mut **tx)
    .await?;
    if let Some(project) = project.filter(|_| finished.rows_affected() == 1) {
        upsert(tx, user, project, Save::New).await?;
    }
    Ok(())
}
