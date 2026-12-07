//! `HomeStackService`: the home stacks a profile can choose (route 3) and the chosen one's card
//! (route 4), from the stack catalog.

use std::sync::Arc;

use crate::domain::stack_catalog::StackCatalog;
use crate::domain::stack_catalog::{HomeStackCard, StackChoice};
use crate::domain::{Page, PageRequest};
use crate::services::{ServiceError, ServiceResult};

/// The home stack use cases.
#[derive(Debug)]
pub struct HomeStackService {
    catalog: Arc<StackCatalog>,
}

/// The choices whose label holds `request.q` (case ignored), one page.
pub(crate) fn search(choices: Vec<StackChoice>, request: &PageRequest) -> Page<StackChoice> {
    let q = request.q.to_lowercase();
    let found = choices
        .into_iter()
        .filter(|c| c.label.to_lowercase().contains(&q))
        .collect();
    Page::slice(found, request)
}

impl HomeStackService {
    /// A service over the catalog.
    #[must_use]
    pub fn new(catalog: Arc<StackCatalog>) -> Self {
        Self { catalog }
    }

    /// Every home stack, each language followed by its frameworks, searched and paged.
    #[must_use]
    pub fn list(&self, request: &PageRequest) -> Page<StackChoice> {
        search(self.catalog.home_choices(), request)
    }

    /// The card of home stack `stack` (a label from the list); 404 for any other text.
    pub fn get(&self, stack: &str) -> ServiceResult<HomeStackCard> {
        self.catalog
            .home_card(stack)
            .ok_or(ServiceError::NotFound("home stack"))
    }
}
