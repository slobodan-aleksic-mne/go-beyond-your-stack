//! The general job titles a role can have (`job_titles`, from the seed).

use async_trait::async_trait;

use crate::ports::RepoError;

/// Reads job titles.
#[async_trait]
pub trait JobTitleRepository: Send + Sync + std::fmt::Debug {
    /// Every title in display order.
    async fn list(&self) -> Result<Vec<String>, RepoError>;
}
