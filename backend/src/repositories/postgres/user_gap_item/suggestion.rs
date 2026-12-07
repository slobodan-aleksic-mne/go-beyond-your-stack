//! Reading a project's suggestions from `user_gap_items`: the rows the AI or the fallback wrote.

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::project_skill::{ProjectSkill, ReviewStatus};
use crate::domain::stack_suggestion::SuggestionSource;
use crate::domain::{SkillId, UserGoalId};
use crate::ports::RepoError;

/// A row as read: skill, name, reason, suggested by the AI, status.
type Row = (Uuid, String, String, bool, String);

/// The suggestion of a row; a status the checks should have kept out is `Corrupt`.
fn suggestion((id, name, reason, ai, status): Row) -> Result<ProjectSkill, RepoError> {
    let status = ReviewStatus::parse(&status);
    Ok(ProjectSkill {
        skill_id: SkillId(id),
        name,
        reason,
        source: if ai {
            SuggestionSource::Ai
        } else {
            SuggestionSource::Fallback
        },
        status: status.ok_or_else(|| RepoError::Corrupt(format!("gap item status of {id}")))?,
    })
}

/// The goal's suggestions, in the order suggested.
pub(super) async fn list(pool: &PgPool, goal: UserGoalId) -> Result<Vec<ProjectSkill>, RepoError> {
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT g.skill_id, s.name, COALESCE(g.reason, ''), g.source = 'ai', g.status
         FROM user_gap_items g JOIN skills s ON s.id = g.skill_id
         WHERE g.user_goal_id = $1 AND g.source IN ('ai', 'fallback') ORDER BY g.id",
    )
    .bind(goal.0)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(suggestion).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_status_is_corrupt() {
        let row = |status: &str| {
            (
                Uuid::nil(),
                "Redis".into(),
                String::new(),
                true,
                status.into(),
            )
        };
        assert!(suggestion(row("rejected")).is_ok());
        let error = suggestion(row("in_gap")).unwrap_err();
        assert!(matches!(error, RepoError::Corrupt(_)));
    }
}
