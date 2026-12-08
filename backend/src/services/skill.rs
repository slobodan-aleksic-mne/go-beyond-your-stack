//! `SkillService`: the one skill search behind every dropdown (route 2).

use std::collections::HashSet;
use std::sync::Arc;

use crate::domain::graph::{SearchScope, SkillGraph, SkillOption, search};
use crate::domain::{Page, PageRequest, SkillId};
use crate::ports::SkillRepository;
use crate::services::ServiceResult;

/// Searches the skill graph and custom skills.
#[derive(Debug)]
pub struct SkillService {
    skills: Arc<dyn SkillRepository>,
}

impl SkillService {
    /// A service over the skill repository.
    #[must_use]
    pub fn new(skills: Arc<dyn SkillRepository>) -> Self {
        Self { skills }
    }

    /// Matches for `request.q`, leaving out `exclude` (skills the caller already picked, which
    /// also count as held for the parents), then, with `offer_custom`, "add as custom".
    pub async fn search(
        &self,
        request: &PageRequest,
        exclude: HashSet<SkillId>,
        offer_custom: bool,
    ) -> ServiceResult<Page<SkillOption>> {
        let graph = SkillGraph::new(self.skills.graph(None).await?);
        let scope = SearchScope {
            have: exclude.clone(),
            exclude,
            offer_custom,
            ..SearchScope::default()
        };
        Ok(search(&graph, &scope, request))
    }
}
