//! Finishing a goal: its time and, for a role or project goal, the project that joins the
//! profile, saved with the step or gap edit that finished it.

use sqlx::{Postgres, Transaction};

use crate::domain::UserId;
use crate::domain::skill_completion::GoalFinish;
use crate::ports::{RepoError, Save};
use crate::repositories::postgres::user_project::upsert;

/// Marks the goal finished now and stores its project, inside `tx` (which holds the user's
/// lock). A goal already finished keeps its time and its project: of two requests at once, the
/// lock lets the second one see the first's.
pub(in crate::repositories::postgres) async fn finish(
    tx: &mut Transaction<'static, Postgres>,
    user: UserId,
    end: &GoalFinish,
) -> Result<(), RepoError> {
    let finished = sqlx::query!(
        "UPDATE user_goals SET finished_at = now()
         WHERE id = $1 AND user_id = $2 AND finished_at IS NULL",
        end.goal.0,
        user.0
    )
    .execute(&mut **tx)
    .await?;
    if let Some(project) = (end.project.as_ref()).filter(|_| finished.rows_affected() == 1) {
        upsert(tx, user, project, Save::New).await?;
    }
    Ok(())
}
