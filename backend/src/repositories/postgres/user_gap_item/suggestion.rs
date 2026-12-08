//! Reading a project's suggestions from `user_gap_items`: the rows the AI or the fallback wrote.

use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::project_skill::{ProjectSkill, ReviewStatus};
use crate::domain::stack_suggestion::SuggestionSource;
use crate::domain::{SkillId, UserGoalId};
use crate::ports::RepoError;

/// A row as read: skill, name, reason, suggested by the AI, status.
struct SuggestionRow {
    skill_id: Uuid,
    name: String,
    reason: String,
    by_ai: bool,
    status: String,
}

/// The suggestion of a row; a status the checks should have kept out is `Corrupt`.
fn suggestion(row: SuggestionRow) -> Result<ProjectSkill, RepoError> {
    let status = ReviewStatus::parse(&row.status);
    Ok(ProjectSkill {
        skill_id: SkillId(row.skill_id),
        name: row.name,
        reason: row.reason,
        source: if row.by_ai {
            SuggestionSource::Ai
        } else {
            SuggestionSource::Fallback
        },
        status: status
            .ok_or_else(|| RepoError::Corrupt(format!("gap item status of {}", row.skill_id)))?,
    })
}

/// The goal's suggestions, in the order suggested.
pub(super) async fn list(pool: &PgPool, goal: UserGoalId) -> Result<Vec<ProjectSkill>, RepoError> {
    let rows = sqlx::query_as!(
        SuggestionRow,
        r#"SELECT g.skill_id, s.name, COALESCE(g.reason, '') AS "reason!",
             g.source = 'ai' AS "by_ai!", g.status
         FROM user_gap_items g JOIN skills s ON s.id = g.skill_id
         WHERE g.user_goal_id = $1 AND g.source IN ('ai', 'fallback') ORDER BY g.id"#,
        goal.0
    )
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(suggestion).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_status_is_corrupt() {
        let row = |by_ai, status: &str| SuggestionRow {
            skill_id: Uuid::nil(),
            name: "Redis".into(),
            reason: String::new(),
            by_ai,
            status: status.into(),
        };
        let source = |by_ai| suggestion(row(by_ai, "rejected")).unwrap().source;
        assert_eq!(source(true), SuggestionSource::Ai);
        assert_eq!(source(false), SuggestionSource::Fallback);
        let error = suggestion(row(true, "in_gap")).unwrap_err();
        assert!(matches!(error, RepoError::Corrupt(_)));
    }
}
