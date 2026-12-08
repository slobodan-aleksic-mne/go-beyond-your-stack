//! Writing a new goal with its suggestions, inside the transaction that creates the user or
//! switches the goal.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::domain::project_skill::{GoalStart, ProjectSkill};
use crate::domain::{UserGoalId, UserId};
use crate::ports::RepoError;

/// Inserts `start` as `user`'s active goal inside `tx`.
pub(in crate::repositories::postgres) async fn insert_goal(
    tx: &mut PgConnection,
    user: UserId,
    start: &GoalStart,
) -> Result<(), RepoError> {
    let (id, goal) = (UserGoalId::new(), &start.goal);
    sqlx::query!(
        "INSERT INTO user_goals (id, user_id, kind, title, stack_id, role_title, description)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
        id.0,
        user.0,
        goal.kind.as_str(),
        &goal.title,
        &goal.stack,
        goal.role.as_deref(),
        goal.description.as_deref()
    )
    .execute(&mut *tx)
    .await?;
    let suggestions = start.suggestions.as_deref().unwrap_or_default();
    insert_suggestions(tx, id, suggestions).await
}

/// Inserts the new goal's suggestions inside `tx`; their ids keep the order.
pub(super) async fn insert_suggestions(
    tx: &mut PgConnection,
    goal: UserGoalId,
    suggestions: &[ProjectSkill],
) -> Result<(), RepoError> {
    for s in suggestions {
        sqlx::query!(
            "INSERT INTO user_gap_items (id, user_goal_id, skill_id, target_level, status, source,
                 reason)
             VALUES ($1, $2, $3, 3, $4, $5, $6)",
            Uuid::now_v7(),
            goal.0,
            s.skill_id.0,
            s.status.as_str(),
            s.source.as_str(),
            &s.reason
        )
        .execute(&mut *tx)
        .await?;
    }
    Ok(())
}
