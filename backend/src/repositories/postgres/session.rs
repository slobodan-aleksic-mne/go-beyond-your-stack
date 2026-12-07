//! `PgSessionRepository`: `sessions`. The newest open session is the current one.

use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::UserId;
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

#[async_trait]
impl SessionRepository for PgSessionRepository {
    async fn create(&self, user: UserId) -> Result<(), RepoError> {
        sqlx::query("INSERT INTO sessions (id, user_id) VALUES ($1, $2)")
            .bind(Uuid::now_v7())
            .bind(user.0)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn current(&self) -> Result<Option<UserId>, RepoError> {
        let user: Option<Uuid> = sqlx::query_scalar(
            "SELECT user_id FROM sessions WHERE ended_at IS NULL
             ORDER BY created_at DESC, id DESC LIMIT 1",
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(user.map(UserId))
    }

    async fn end_all(&self) -> Result<(), RepoError> {
        sqlx::query("UPDATE sessions SET ended_at = now() WHERE ended_at IS NULL")
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
