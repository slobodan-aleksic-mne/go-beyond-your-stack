//! Opening write transactions: the timeouts every write starts with, then the user's row lock,
//! always in that order (AGENTS.md "Concurrency and transactions").

use sqlx::{PgPool, Postgres, Transaction};

use crate::domain::UserId;
use crate::ports::RepoError;

/// A write transaction with the timeouts every write starts with; alone only for a user not
/// stored yet, whose new row is then the first lock.
pub async fn begin_timed(pool: &PgPool) -> Result<Transaction<'static, Postgres>, RepoError> {
    let mut tx = pool.begin().await?;
    for sql in [
        "SET LOCAL lock_timeout = '5s'",
        "SET LOCAL statement_timeout = '10s'",
    ] {
        sqlx::query(sql).execute(&mut *tx).await?;
    }
    Ok(tx)
}

/// A write transaction for one user: timeouts, then that user's row lock, so every write for a
/// user runs in one order (no deadlocks) and one at a time. An unknown user is `NotFound`.
pub async fn begin_write(
    pool: &PgPool,
    user: UserId,
) -> Result<Transaction<'static, Postgres>, RepoError> {
    let mut tx = begin_timed(pool).await?;
    sqlx::query("SELECT 1 FROM users WHERE id = $1 FOR UPDATE")
        .bind(user.0)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(RepoError::NotFound("user"))?;
    Ok(tx)
}
