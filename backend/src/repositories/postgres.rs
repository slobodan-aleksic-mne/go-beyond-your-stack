//! Postgres adapters, one file per stored entity, plus what they all share: the write
//! transaction in the fixed lock order, the error mapping, and paging and search helpers.

use sqlx::{PgPool, Postgres, Transaction};

use crate::domain::{PageRequest, UserId};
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
    fn non_database_errors_are_storage_failures() {
        assert!(matches!(
            RepoError::from(sqlx::Error::RowNotFound),
            RepoError::Storage(_)
        ));
    }
}
