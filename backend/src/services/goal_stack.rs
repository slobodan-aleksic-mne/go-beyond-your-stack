//! `GoalStackService`: the goal stacks for a home stack (route 5), nearest first, each with the
//! head start that home stack's skills give.

use std::sync::Arc;

use crate::domain::stack_catalog::StackCatalog;
use crate::domain::stack_catalog::StackChoice;
use crate::domain::{Page, PageRequest};
use crate::services::home_stack::search;

/// The goal stack use case.
#[derive(Debug)]
pub struct GoalStackService {
    catalog: Arc<StackCatalog>,
}

impl GoalStackService {
    /// A service over the catalog.
    #[must_use]
    pub fn new(catalog: Arc<StackCatalog>) -> Self {
        Self { catalog }
    }

    /// The goal stacks for `home` (empty: every stack, no distance), searched and paged.
    #[must_use]
    pub fn list(&self, home: &str, request: &PageRequest) -> Page<StackChoice> {
        search(self.catalog.goal_choices(home), request)
    }
}
