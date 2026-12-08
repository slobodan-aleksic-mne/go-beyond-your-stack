//! `OnboardingCheckService`: the wizard's draft checked step by step (route 10), with the
//! quick-add skills and goal stacks for its home stack. Nothing is saved.

use std::collections::HashSet;
use std::sync::Arc;

use crate::domain::graph::SkillGraph;
use crate::domain::graph::quick_add::{QuickAddSkill, quick_adds};
use crate::domain::onboarding_check::{
    Draft, DraftFacts, WizardCheck, WizardStep, check_draft, wizard_check,
};
use crate::domain::stack_catalog::{StackCatalog, StackChoice};
use crate::domain::{FieldErrors, SkillId};
use crate::ports::{JobTitleRepository, SkillRepository};
use crate::services::ServiceResult;

/// The check with what the wizard offers next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnboardingView {
    /// The steps, progress and errors.
    pub check: WizardCheck,
    /// Skills common for the home stack that the draft lacks.
    pub quick_add: Vec<QuickAddSkill>,
    /// The goal stacks for the home stack, nearest first.
    pub goal_stacks: Vec<StackChoice>,
}

/// The onboarding check use case.
#[derive(Debug)]
pub struct OnboardingCheckService {
    catalog: Arc<StackCatalog>,
    skills: Arc<dyn SkillRepository>,
    titles: Arc<dyn JobTitleRepository>,
}

impl OnboardingCheckService {
    /// A service over the catalog, the skill graph and the role titles.
    #[must_use]
    pub fn new(
        catalog: Arc<StackCatalog>,
        skills: Arc<dyn SkillRepository>,
        titles: Arc<dyn JobTitleRepository>,
    ) -> Self {
        Self {
            catalog,
            skills,
            titles,
        }
    }

    /// The check of `draft` with the steps the user `confirmed`; 422 for an unknown step id.
    /// The draft's own mistakes are part of the answer, never an error.
    pub async fn create(
        &self,
        draft: Draft,
        confirmed: &[String],
    ) -> ServiceResult<OnboardingView> {
        let confirmed: Option<Vec<WizardStep>> =
            confirmed.iter().map(|id| WizardStep::parse(id)).collect();
        let Some(confirmed) = confirmed else {
            let mut errors = FieldErrors::default();
            errors.add("confirmed", "Unknown wizard step.");
            return Err(errors.into());
        };
        let roles = self.titles.list().await?;
        let graph = SkillGraph::new(self.skills.graph(None).await?);
        let mut checked = check_draft(&self.catalog, &roles, &graph, &draft);
        let held: HashSet<SkillId> = draft.skills.iter().map(|s| s.skill_id).collect();
        let quick_add = quick_adds(&graph, checked.chain.as_deref().unwrap_or_default(), &held);
        let goal_stacks = std::mem::take(&mut checked.goal_stacks);
        let check = wizard_check(DraftFacts {
            name: &draft.name,
            confirmed,
            checked,
        });
        Ok(OnboardingView {
            check,
            quick_add,
            goal_stacks,
        })
    }
}
