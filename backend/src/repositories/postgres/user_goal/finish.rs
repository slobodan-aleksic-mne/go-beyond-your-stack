//! Finishing a goal: its time and, for a role or project goal, the project that joins the
//! profile, in one transaction.

use sqlx::PgPool;

use crate::domain::{UserGoalId, UserId, UserProject};
use crate::ports::{RepoError, Save};
use crate::repositories::postgres::begin_write;
use crate::repositories::postgres::user_project::upsert;

/// Marks the goal finished now and stores `project`. A goal already finished keeps its time and
/// its project: of two requests at once, the user's lock lets the second one see the first's.
pub(super) async fn finish(
    pool: &PgPool,
    user: UserId,
    goal: UserGoalId,
    project: Option<&UserProject>,
) -> Result<(), RepoError> {
    let mut tx = begin_write(pool, user).await?;
    let finished = sqlx::query!(
        "UPDATE user_goals SET finished_at = now()
         WHERE id = $1 AND user_id = $2 AND finished_at IS NULL",
        goal.0,
        user.0
    )
    .execute(&mut *tx)
    .await?;
    if let Some(project) = project.filter(|_| finished.rows_affected() == 1) {
        upsert(&mut tx, user, project, Save::New).await?;
    }
    Ok(tx.commit().await?)
}
