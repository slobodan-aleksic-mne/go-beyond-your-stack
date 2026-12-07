//! `InMemoryJobTitleRepository`.

use async_trait::async_trait;
use backend::ports::{JobTitleRepository, RepoError};

use super::Store;

/// Job titles in memory (`seed/job_titles.json`).
#[derive(Debug, Clone)]
pub struct InMemoryJobTitleRepository(pub Store);

#[async_trait]
impl JobTitleRepository for InMemoryJobTitleRepository {
    async fn list(&self) -> Result<Vec<String>, RepoError> {
        Ok(self.0.lock().job_titles.clone())
    }
}
