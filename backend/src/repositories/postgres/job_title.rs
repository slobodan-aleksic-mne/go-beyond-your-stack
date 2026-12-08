//! `PgJobTitleRepository`: `job_titles`, seeded from `seed/job_titles.json`.

use async_trait::async_trait;
use sqlx::PgPool;

use crate::ports::{JobTitleRepository, RepoError};

/// Job titles in Postgres.
#[derive(Debug, Clone)]
pub struct PgJobTitleRepository {
    pool: PgPool,
}

impl PgJobTitleRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl JobTitleRepository for PgJobTitleRepository {
    async fn list(&self) -> Result<Vec<String>, RepoError> {
        let titles = sqlx::query_scalar!("SELECT title FROM job_titles ORDER BY position")
            .fetch_all(&self.pool)
            .await?;
        Ok(titles)
    }
}
