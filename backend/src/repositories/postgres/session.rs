//! `PgSessionRepository`: `sessions`. Postgres hashes the browser's key, so the key itself is
//! never stored.

use async_trait::async_trait;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::begin_write;
use super::user::{UserRow, user as user_of};
use crate::domain::{SessionToken, User, UserId};
use crate::ports::{RepoError, SessionRepository};

/// Sessions in Postgres.
#[derive(Debug, Clone)]
pub struct PgSessionRepository {
    pool: PgPool,
}

impl PgSessionRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Ends the browser's open session inside `tx`, if any.
async fn end(tx: &mut PgConnection, token: &SessionToken) -> Result<(), RepoError> {
    sqlx::query(
        "UPDATE sessions SET ended_at = now()
         WHERE token_hash = sha256(convert_to($1, 'UTF8')) AND ended_at IS NULL",
    )
    .bind(token.expose())
    .execute(tx)
    .await?;
    Ok(())
}

/// Signs the browser in as `user` inside `tx` (the user's row is locked, or new).
pub(super) async fn open_in(
    tx: &mut PgConnection,
    token: &SessionToken,
    user: UserId,
) -> Result<(), RepoError> {
    end(&mut *tx, token).await?;
    sqlx::query(
        "INSERT INTO sessions (id, user_id, token_hash)
         VALUES ($1, $2, sha256(convert_to($3, 'UTF8')))",
    )
    .bind(Uuid::now_v7())
    .bind(user.0)
    .bind(token.expose())
    .execute(tx)
    .await?;
    Ok(())
}

#[async_trait]
impl SessionRepository for PgSessionRepository {
    async fn open(&self, token: &SessionToken, user: UserId) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        open_in(&mut tx, token, user).await?;
        Ok(tx.commit().await?)
    }

    async fn current(&self, token: &SessionToken) -> Result<Option<UserId>, RepoError> {
        let user: Option<Uuid> = sqlx::query_scalar(
            "SELECT user_id FROM sessions
             WHERE token_hash = sha256(convert_to($1, 'UTF8')) AND ended_at IS NULL",
        )
        .bind(token.expose())
        .fetch_optional(&self.pool)
        .await?;
        Ok(user.map(UserId))
    }

    async fn profiles(&self, token: &SessionToken) -> Result<Vec<User>, RepoError> {
        let rows: Vec<UserRow> = sqlx::query_as(
            "SELECT id, name, home_stack FROM users
             WHERE id IN (SELECT user_id FROM sessions
                          WHERE token_hash = sha256(convert_to($1, 'UTF8')))
             ORDER BY created_at, id",
        )
        .bind(token.expose())
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(user_of).collect())
    }

    async fn close(&self, token: &SessionToken) -> Result<(), RepoError> {
        let mut connection = self.pool.acquire().await?;
        end(&mut connection, token).await
    }
}
