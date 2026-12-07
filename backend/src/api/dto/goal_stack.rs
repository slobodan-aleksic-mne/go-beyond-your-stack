//! DTOs for `GET /api/v1/goal-stacks` (route 5).

use serde::Deserialize;

use crate::api::dto::home_stack::StackOption;
use crate::api::paging::Page;

/// `?home=`, next to the paging parameters: the home stack distances are measured from.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct GoalStackQuery {
    /// A home stack label; none lists every stack with no distance.
    pub home: Option<String>,
}

/// A page of goal stacks.
pub type GoalStackPage = Page<StackOption>;
