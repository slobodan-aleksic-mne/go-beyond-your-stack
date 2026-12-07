//! Postgres adapters, one file per stored entity, plus what they all share: the write
//! transaction in the fixed lock order, the error mapping, and paging and search helpers.

pub mod job_title;
pub mod session;
pub mod skill;
pub mod skill_completion;
pub mod skill_content;
pub mod skill_explanation;
pub mod skill_quiz;
pub mod user;
pub mod user_gap_item;
pub mod user_goal;
pub mod user_path;
pub mod user_project;
pub mod user_role;
pub mod user_setting;
pub mod user_skill;

pub use job_title::PgJobTitleRepository;
pub use session::PgSessionRepository;
pub use skill::PgSkillRepository;
pub use skill_completion::PgSkillCompletionRepository;
pub use skill_content::PgSkillContentRepository;
pub use skill_explanation::PgSkillExplanationRepository;
pub use skill_quiz::PgSkillQuizRepository;
pub use user::PgUserRepository;
pub use user_gap_item::PgUserGapItemRepository;
pub use user_goal::PgUserGoalRepository;
pub use user_path::PgUserPathRepository;
pub use user_project::PgUserProjectRepository;
pub use user_role::PgUserRoleRepository;
pub use user_setting::PgUserSettingRepository;
pub use user_skill::PgUserSkillRepository;

use std::time::Duration;

use sqlx::{PgPool, Postgres, Transaction, postgres::PgPoolOptions};

use crate::domain::{PageRequest, Span, UserId};
use crate::ports::RepoError;

/// Every sqlx error becomes a `RepoError`, so repositories can use a plain `?`.
/// Lock timeout (`55P03`) and unique violation (`23505`) are conflicts (409).
impl From<sqlx::Error> for RepoError {
    fn from(error: sqlx::Error) -> Self {
        match error
            .as_database_error()
            .and_then(sqlx::error::DatabaseError::code)
            .as_deref()
        {
            Some("55P03" | "23505") => Self::Conflict("Your data changed meanwhile.".into()),
            _ => Self::Storage(Box::new(error)),
        }
    }
}

/// Connects the pool (gives up after 5 s per connection, so a missing database fails fast).
pub async fn connect(database_url: &str) -> Result<PgPool, RepoError> {
    let options = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5));
    Ok(options.connect(database_url).await?)
}

/// Applies `migrations/` (sqlx locks them itself, so parallel starts are safe).
pub async fn migrate(pool: &PgPool) -> Result<(), RepoError> {
    sqlx::migrate!()
        .run(pool)
        .await
        .map_err(|error| RepoError::Storage(Box::new(error)))
}

/// Opens a write transaction for one user: timeouts first, then that user's row lock, so
/// every write for a user runs in the same order (no deadlocks) and one at a time.
/// An unknown user is `NotFound`. The transaction rolls back if it is dropped uncommitted.
pub async fn begin_write(
    pool: &PgPool,
    user: UserId,
) -> Result<Transaction<'static, Postgres>, RepoError> {
    let mut tx = pool.begin().await?;
    sqlx::query("SET LOCAL lock_timeout = '5s'")
        .execute(&mut *tx)
        .await?;
    sqlx::query("SET LOCAL statement_timeout = '10s'")
        .execute(&mut *tx)
        .await?;
    sqlx::query("SELECT 1 FROM users WHERE id = $1 FOR UPDATE")
        .bind(user.0)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(RepoError::NotFound("user"))?;
    Ok(tx)
}

/// `LIMIT` and `OFFSET` for a page, as the `bigint`s Postgres binds.
#[must_use]
pub fn limit_offset(request: &PageRequest) -> (i64, i64) {
    (i64::from(request.limit), i64::from(request.offset))
}

/// The `COUNT(*) OVER ()` of a page's rows (0 when the page is empty) as a total.
pub fn total(count: Option<i64>) -> Result<u64, RepoError> {
    u64::try_from(count.unwrap_or(0)).map_err(|e| RepoError::Corrupt(e.to_string()))
}

/// A `smallint` the schema keeps small (a level, years, a weekday) as a `u8`; anything else is
/// corrupt data.
pub fn small(value: i16) -> Result<u8, RepoError> {
    u8::try_from(value).map_err(|e| RepoError::Corrupt(e.to_string()))
}

/// A stored year as a `u16`; a negative one is corrupt data.
pub fn year(value: i16) -> Result<u16, RepoError> {
    u16::try_from(value).map_err(|e| RepoError::Corrupt(e.to_string()))
}

/// A year to store (`u16` years past 32767 never pass validation).
#[must_use]
pub fn year_column(year: u16) -> i16 {
    i16::try_from(year).unwrap_or(i16::MAX)
}

/// A stored role's or project's years.
pub fn span(start: i16, end: Option<i16>) -> Result<Span, RepoError> {
    Ok(Span {
        start: year(start)?,
        end: end.map(year).transpose()?,
    })
}

/// A case-insensitive "contains" pattern for `ILIKE $n ESCAPE '\'`: the user's `%`, `_` and
/// `\` match themselves, never as wildcards.
#[must_use]
pub fn contains_pattern(q: &str) -> String {
    let mut pattern = String::with_capacity(q.len() + 2);
    pattern.push('%');
    for c in q.chars() {
        if matches!(c, '%' | '_' | '\\') {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    pattern.push('%');
    pattern
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_text_is_never_a_wildcard() {
        assert_eq!(contains_pattern("dja"), "%dja%");
        assert_eq!(contains_pattern("50%_a\\b"), "%50\\%\\_a\\\\b%");
        assert_eq!(contains_pattern(""), "%%");
    }

    #[test]
    fn paging_values_and_totals() {
        let request = PageRequest::parse(None, Some("40"), Some(20)).unwrap();
        assert_eq!(limit_offset(&request), (20, 40));
        assert_eq!(total(None).unwrap(), 0);
        assert_eq!(total(Some(45)).unwrap(), 45);
        assert!(matches!(total(Some(-1)), Err(RepoError::Corrupt(_))));
    }

    #[test]
    fn small_columns_fit_a_byte_or_are_corrupt() {
        assert_eq!(small(60).unwrap(), 60);
        assert!(matches!(small(-1), Err(RepoError::Corrupt(_))));
        assert_eq!(span(2019, Some(2021)).unwrap().end, Some(2021));
        assert!(matches!(span(2019, Some(-1)), Err(RepoError::Corrupt(_))));
        assert_eq!((year_column(2026), year_column(u16::MAX)), (2026, i16::MAX));
    }

    #[test]
    fn non_database_errors_are_storage_failures() {
        assert!(matches!(
            RepoError::from(sqlx::Error::RowNotFound),
            RepoError::Storage(_)
        ));
    }

    async fn user(pool: &PgPool) -> UserId {
        let user = UserId::new();
        sqlx::query("INSERT INTO users (id, name) VALUES ($1, 'Ana')")
            .bind(user.0)
            .execute(pool)
            .await
            .unwrap();
        user
    }

    #[sqlx::test]
    async fn a_write_locks_its_user_and_sets_the_timeouts(pool: PgPool) {
        let ana = user(&pool).await;
        let mut tx = begin_write(&pool, ana).await.unwrap();
        let timeout: String = sqlx::query_scalar("SHOW lock_timeout")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert_eq!(timeout, "5s");
        // A second writer for the same user waits for the lock, then gives up as a conflict.
        let mut other = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL lock_timeout = '50ms'")
            .execute(&mut *other)
            .await
            .unwrap();
        let blocked = sqlx::query("SELECT 1 FROM users WHERE id = $1 FOR UPDATE")
            .bind(ana.0)
            .execute(&mut *other)
            .await
            .unwrap_err();
        assert!(matches!(RepoError::from(blocked), RepoError::Conflict(_)));
        tx.commit().await.unwrap();
    }

    #[sqlx::test]
    async fn an_unknown_user_cannot_write(pool: PgPool) {
        let error = begin_write(&pool, UserId::new()).await.unwrap_err();
        assert!(matches!(error, RepoError::NotFound("user")));
    }

    #[sqlx::test]
    async fn a_unique_violation_is_a_conflict_and_a_check_is_not(pool: PgPool) {
        let ana = user(&pool).await;
        let again = sqlx::query("INSERT INTO users (id, name) VALUES ($1, 'Ana')")
            .bind(ana.0)
            .execute(&pool)
            .await
            .unwrap_err();
        assert!(matches!(RepoError::from(again), RepoError::Conflict(_)));
        let check = sqlx::query("INSERT INTO users (id, name) VALUES ($1, '')")
            .bind(UserId::new().0)
            .execute(&pool)
            .await
            .unwrap_err();
        assert!(matches!(RepoError::from(check), RepoError::Storage(_)));
    }

    #[sqlx::test]
    async fn migrations_are_idempotent(pool: PgPool) {
        migrate(&pool).await.unwrap();
    }

    #[sqlx::test]
    async fn a_changed_migration_is_a_storage_error(pool: PgPool) {
        sqlx::query("UPDATE _sqlx_migrations SET checksum = '\\x00'::bytea")
            .execute(&pool)
            .await
            .unwrap();
        assert!(matches!(migrate(&pool).await, Err(RepoError::Storage(_))));
    }

    #[tokio::test]
    async fn an_unreachable_database_fails_fast() {
        let error = connect("postgres://nobody@127.0.0.1:1/none")
            .await
            .unwrap_err();
        assert!(matches!(error, RepoError::Storage(_)));
    }
}

/// Fixtures for the journey repositories' tests.
#[cfg(test)]
pub(crate) mod testing {
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::PgUserGoalRepository;
    use crate::domain::user_path::{PathChangeKind, PathDiff, PathStepRow};
    use crate::domain::{GoalKind, NewGoal, NewPath, SkillId, UserGoalId, UserId};
    use crate::ports::UserGoalRepository;

    /// A stack goal on plan `stack`.
    pub(crate) fn stack_goal(stack: &str) -> NewGoal {
        NewGoal {
            kind: GoalKind::Stack,
            title: stack.to_owned(),
            stack: stack.to_owned(),
            role: None,
            description: None,
        }
    }

    /// A stored user with a stored skill and an active goal.
    pub(crate) async fn journey(pool: &PgPool) -> (UserId, UserGoalId, SkillId) {
        let (user, skill) = (UserId::new(), SkillId(Uuid::now_v7()));
        sqlx::query("INSERT INTO users (id, name) VALUES ($1, 'Mia')")
            .bind(user.0)
            .execute(pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO skills (id, name, source) VALUES ($1, 'Ecto', 'stack')")
            .bind(skill.0)
            .execute(pool)
            .await
            .unwrap();
        let repo = PgUserGoalRepository::new(pool.clone());
        let goal = repo.choose(user, &stack_goal("elixir")).await.unwrap();
        (user, goal.id, skill)
    }

    /// A version with one step on `skill`.
    pub(crate) fn path(skill: SkillId) -> NewPath {
        let step = PathStepRow {
            skill_id: skill,
            target: 3,
            tier: 2,
            hours: 6,
            why: "Next".into(),
        };
        let diff = PathDiff {
            change: PathChangeKind::Add,
            names: "Ecto".into(),
            hours: 6,
            kept: Vec::new(),
            lines: Vec::new(),
            place: String::new(),
        };
        NewPath {
            reason: "you changed your gap".into(),
            steps: vec![step],
            diff,
        }
    }
}
