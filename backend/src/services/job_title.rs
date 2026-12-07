//! `JobTitleService`: the general job titles a role can have, searched and paged (route 7).

use std::sync::Arc;

use crate::domain::{Page, PageRequest};
use crate::ports::JobTitleRepository;
use crate::services::ServiceResult;

/// The job title use case.
#[derive(Debug)]
pub struct JobTitleService {
    titles: Arc<dyn JobTitleRepository>,
}

impl JobTitleService {
    /// A service over the job title repository.
    #[must_use]
    pub fn new(titles: Arc<dyn JobTitleRepository>) -> Self {
        Self { titles }
    }

    /// The titles holding `request.q` (case ignored), in display order, one page.
    pub async fn list(&self, request: &PageRequest) -> ServiceResult<Page<String>> {
        let q = request.q.to_lowercase();
        let matches: Vec<String> = self
            .titles
            .list()
            .await?
            .into_iter()
            .filter(|title| title.to_lowercase().contains(&q))
            .collect();
        Ok(Page::slice(matches, request))
    }
}
