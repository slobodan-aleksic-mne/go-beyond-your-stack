//! DTOs for `GET /api/v1/job-titles` (route 7): general titles only, as dropdown options.

use serde::Serialize;
use ts_rs::TS;

use crate::api::paging::Page;

/// One choice in a dropdown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SelectOption {
    /// What is sent back ("Backend Engineer").
    pub value: String,
    /// What is shown.
    pub label: String,
}

impl From<String> for SelectOption {
    fn from(title: String) -> Self {
        Self {
            label: title.clone(),
            value: title,
        }
    }
}

/// A page of job titles.
pub type JobTitlePage = Page<SelectOption>;
