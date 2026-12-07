//! `GoalRoleService`: the roles a goal can aim for (route 6): the same general titles as job
//! titles; the stack is picked next to it.

use std::sync::Arc;

use crate::domain::{Page, PageRequest};
use crate::services::{JobTitleService, ServiceResult};

/// The goal role use case.
#[derive(Debug)]
pub struct GoalRoleService {
    titles: Arc<JobTitleService>,
}

impl GoalRoleService {
    /// A service over the job titles.
    #[must_use]
    pub fn new(titles: Arc<JobTitleService>) -> Self {
        Self { titles }
    }

    /// The titles holding `request.q`, in display order, one page.
    pub async fn list(&self, request: &PageRequest) -> ServiceResult<Page<String>> {
        self.titles.list(request).await
    }
}
