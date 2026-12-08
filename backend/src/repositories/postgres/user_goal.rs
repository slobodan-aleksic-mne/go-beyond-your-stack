//! `PgUserGoalRepository`: `user_goals`. A switch runs in one transaction under the user's row
//! lock; the partial unique index keeps one active goal per user.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use super::begin_write;

mod finish;
mod guard;
mod insert;

use crate::domain::project_skill::GoalStart;
use crate::domain::user_goal::UnknownGoalKind;
use crate::domain::{GoalKind, NewGoal, UserGoal, UserGoalId, UserId};
use crate::ports::{RepoError, UserGoalRepository};
pub(super) use finish::finish;
pub(super) use guard::own_goal;
pub(super) use insert::insert_goal;
use insert::insert_suggestions;

/// Goals in Postgres.
#[derive(Debug, Clone)]
pub struct PgUserGoalRepository {
    pool: PgPool,
}

impl PgUserGoalRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// A `user_goals` row.
struct GoalRow {
    id: Uuid,
    user_id: Uuid,
    kind: String,
    title: String,
    stack_id: Option<String>,
    role_title: Option<String>,
    description: Option<String>,
    active: bool,
    finished_at: Option<DateTime<Utc>>,
}

/// A stored kind; an unknown one is corrupt data.
fn kind_of(text: &str) -> Result<GoalKind, RepoError> {
    text.parse()
        .map_err(|e: UnknownGoalKind| RepoError::Corrupt(e.to_string()))
}

/// A row as a goal; an unknown kind is corrupt data.
fn goal(row: GoalRow) -> Result<UserGoal, RepoError> {
    Ok(UserGoal {
        id: UserGoalId(row.id),
        user: UserId(row.user_id),
        goal: NewGoal {
            kind: kind_of(&row.kind)?,
            title: row.title,
            stack: row.stack_id.unwrap_or_default(),
            role: row.role_title,
            description: row.description,
        },
        is_active: row.active,
        finished_at: row.finished_at,
    })
}

#[async_trait]
impl UserGoalRepository for PgUserGoalRepository {
    async fn list(&self, user: UserId) -> Result<Vec<UserGoal>, RepoError> {
        let rows = sqlx::query_as!(
            GoalRow,
            "SELECT id, user_id, kind, title, stack_id, role_title, description, active, finished_at
             FROM user_goals WHERE user_id = $1 ORDER BY active DESC, created_at DESC, id DESC",
            user.0
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter().map(goal).collect()
    }

    async fn choose(&self, user: UserId, start: &GoalStart) -> Result<UserGoal, RepoError> {
        let new = &start.goal;
        let mut tx = begin_write(&self.pool, user).await?;
        sqlx::query!(
            "UPDATE user_goals SET active = false WHERE user_id = $1 AND active",
            user.0
        )
        .execute(&mut *tx)
        .await?;
        // An unfinished goal the same as the new one comes back with its path.
        let same: Option<Uuid> = sqlx::query_scalar!(
            "SELECT id FROM user_goals WHERE user_id = $1 AND finished_at IS NULL AND kind = $2
               AND title = $3 AND stack_id = $4 AND role_title IS NOT DISTINCT FROM $5
               AND description IS NOT DISTINCT FROM $6
             ORDER BY created_at DESC LIMIT 1",
            user.0,
            new.kind.as_str(),
            &new.title,
            &new.stack,
            new.role.as_deref(),
            new.description.as_deref()
        )
        .fetch_optional(&mut *tx)
        .await?;
        let id = same.unwrap_or_else(|| UserGoalId::new().0);
        let row = sqlx::query_as!(
            GoalRow,
            "INSERT INTO user_goals (id, user_id, kind, title, stack_id, role_title, description)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (id) DO UPDATE SET active = true
             RETURNING id, user_id, kind, title, stack_id, role_title, description, active,
                 finished_at",
            id,
            user.0,
            new.kind.as_str(),
            &new.title,
            &new.stack,
            new.role.as_deref(),
            new.description.as_deref()
        )
        .fetch_one(&mut *tx)
        .await?;
        if same.is_none() {
            // `None`: expected back, but finished meanwhile. The user looks again first.
            let changed = || RepoError::Conflict("Your goals changed meanwhile.".into());
            let suggestions = start.suggestions.as_deref().ok_or_else(changed)?;
            insert_suggestions(&mut tx, UserGoalId(id), suggestions).await?;
        }
        tx.commit().await?;
        goal(row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::skill_completion::GoalFinish;
    use crate::ports::SkillCompletionRepository;
    use crate::repositories::postgres::PgSkillCompletionRepository;
    use crate::repositories::postgres::testing::{journey, stack_goal};

    #[test]
    fn stored_kinds_parse_or_are_corrupt() {
        assert_eq!(kind_of("role").unwrap(), GoalKind::Role);
        assert!(matches!(kind_of("job"), Err(RepoError::Corrupt(_))));
    }

    #[sqlx::test]
    async fn a_finished_goal_stays_finished_and_a_new_choice_is_a_new_goal(pool: PgPool) {
        let (user, goal, skill) = journey(&pool).await;
        let steps = PgSkillCompletionRepository::new(pool.clone());
        let repo = PgUserGoalRepository::new(pool);
        let project = None;
        let end = GoalFinish { goal, project };
        steps.complete(user, skill, 3, Some(&end)).await.unwrap();
        let finished = repo.list(user).await.unwrap()[0].finished_at;
        steps.complete(user, skill, 3, Some(&end)).await.unwrap();
        assert_eq!(repo.list(user).await.unwrap()[0].finished_at, finished);
        assert!(finished.is_some());
        let again = repo.choose(user, &stack_goal("elixir")).await.unwrap();
        assert_ne!(again.id, goal, "a finished goal is not resumed");
        let mut gone = stack_goal("rust");
        gone.suggestions = None;
        let gone = repo.choose(user, &gone).await;
        assert!(matches!(gone, Err(RepoError::Conflict(_))), "not there");
        let goals = repo.list(user).await.unwrap();
        assert_eq!(
            (goals.len(), goals[0].id, goals[1].is_active),
            (2, again.id, false)
        );
    }
}
