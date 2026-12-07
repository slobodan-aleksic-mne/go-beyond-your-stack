//! `UserService`: create a profile from the onboarding draft, read it with its header facts,
//! rename it or change its home stack (routes 13–15).

use std::sync::Arc;

use crate::domain::graph::SkillGraph;
use crate::domain::onboarding_check::{Draft, check_draft};
use crate::domain::stack_catalog::StackCatalog;
use crate::domain::user::{self, HOME_STACK_MAX};
use crate::domain::{FieldErrors, User, UserFact, UserId, UserSettings};
use crate::ports::{JobTitleRepository, SkillRepository, UserRepository, UserSkillRepository};
use crate::services::{ProjectSkillService, ServiceError, ServiceResult};

/// A change to the profile header: a new name, or a new home stack (`Some(None)` clears it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserChange {
    /// Rename.
    Name(String),
    /// Set or clear the home stack.
    HomeStack(Option<String>),
}

/// A user as the profile header shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserProfile {
    /// The stored user.
    pub user: User,
    /// What the profile drives.
    pub tagline: String,
    /// Experience, home skills, learned on the path, strongest skill.
    pub facts: Vec<UserFact>,
}

/// The profile use cases.
#[derive(Debug)]
pub struct UserService {
    users: Arc<dyn UserRepository>,
    user_skills: Arc<dyn UserSkillRepository>,
    skills: Arc<dyn SkillRepository>,
    titles: Arc<dyn JobTitleRepository>,
    catalog: Arc<StackCatalog>,
    projects: Arc<ProjectSkillService>,
}

impl UserService {
    /// A service over the given repositories, the role titles, the stack catalog and
    /// the project suggestions.
    #[must_use]
    pub fn new(
        users: Arc<dyn UserRepository>,
        user_skills: Arc<dyn UserSkillRepository>,
        skills: Arc<dyn SkillRepository>,
        titles: Arc<dyn JobTitleRepository>,
        catalog: Arc<StackCatalog>,
        projects: Arc<ProjectSkillService>,
    ) -> Self {
        Self {
            users,
            user_skills,
            skills,
            titles,
            catalog,
            projects,
        }
    }

    /// Saves the onboarding draft: the profile, its skills and, when one is picked, its first
    /// goal, under the wizard's own rules (`check_draft`). 404 for a skill the graph lacks, 422
    /// for invalid fields (the 404 is checked first). The home stack is stored as its chain's
    /// label.
    pub async fn create(&self, draft: Draft) -> ServiceResult<UserProfile> {
        let graph = SkillGraph::new(self.skills.graph().await?);
        if draft.skills.iter().any(|s| graph.get(s.skill_id).is_none()) {
            return Err(ServiceError::NotFound("skill"));
        }
        let roles = self.titles.list().await?;
        let checked = check_draft(&self.catalog, &roles, &graph, &draft);
        checked.errors.finish()?;
        let user = User {
            id: UserId::new(),
            name: draft.name.trim().to_owned(),
            home_stack: checked.chain,
        };
        let settings = UserSettings::default();
        let start = match checked.goal {
            Some(goal) => {
                let have = draft.skills.iter().map(|s| s.skill_id).collect();
                Some((self.projects.start(goal, &have, settings.ai_assistance)).await?)
            }
            None => None,
        };
        self.users
            .create(&user, &settings, &draft.skills, start.as_ref())
            .await?;
        self.get(user.id).await
    }

    /// The profile header; 404 for an unknown user.
    pub async fn get(&self, id: UserId) -> ServiceResult<UserProfile> {
        let user = self.users.get(id).await?;
        let skills = self.user_skills.list(id).await?;
        Ok(UserProfile {
            facts: user::facts(&user, &skills, 0),
            tagline: user::tagline(None),
            user,
        })
    }

    /// Renames the user or changes the home stack; 422 for an invalid value.
    pub async fn update(&self, id: UserId, change: UserChange) -> ServiceResult<UserProfile> {
        let mut user = self.users.get(id).await?;
        match change {
            UserChange::Name(name) => user.name = user::checked_name(&name)?,
            UserChange::HomeStack(stack) => {
                let mut errors = FieldErrors::default();
                user.home_stack = self.home_stack(stack, &mut errors);
                errors.finish()?;
            }
        }
        self.users.update(&user).await?;
        self.get(id).await
    }

    /// A home stack as its chain's label, `None` when blank; too long or not in the list is a
    /// field error on `homeStack`.
    fn home_stack(&self, stack: Option<String>, errors: &mut FieldErrors) -> Option<String> {
        let stack = stack
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())?;
        errors.optional_text("homeStack", Some(&stack), HOME_STACK_MAX);
        let chain = self.catalog.home_chain(&stack).map(|c| c.label.clone());
        if chain.is_none() {
            errors.add("homeStack", "Pick your home stack from the list.");
        }
        chain
    }

    /// Every saved profile, oldest first (to sign back in as one).
    pub async fn list(&self) -> ServiceResult<Vec<User>> {
        Ok(self.users.list().await?)
    }

    /// Resets the demo profile to the demo data.
    pub async fn reset_demo(&self) -> ServiceResult<()> {
        Ok(self.users.reset_demo().await?)
    }
}
