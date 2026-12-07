//! `InMemoryUserGoalRepository`: no goal is ever stored in memory (journey routes are tested
//! through `pg_app`), so a profile reads as one before its first goal.

use async_trait::async_trait;
use backend::domain::project_skill::GoalStart;
use backend::domain::{UserGoal, UserGoalId, UserId, UserProject};
use backend::ports::{RepoError, UserGoalRepository};

/// Goals in memory: always none.
#[derive(Debug, Clone, Copy, Default)]
pub struct InMemoryUserGoalRepository;

/// What a write answers.
fn postgres_only() -> RepoError {
    RepoError::Corrupt("goals are stored in Postgres only: use pg_app".into())
}

#[async_trait]
impl UserGoalRepository for InMemoryUserGoalRepository {
    async fn list(&self, _user: UserId) -> Result<Vec<UserGoal>, RepoError> {
        Ok(Vec::new())
    }

    async fn choose(&self, _user: UserId, _start: &GoalStart) -> Result<UserGoal, RepoError> {
        Err(postgres_only())
    }

    async fn finish(
        &self,
        _user: UserId,
        _goal: UserGoalId,
        _project: Option<&UserProject>,
    ) -> Result<(), RepoError> {
        Err(postgres_only())
    }
}
