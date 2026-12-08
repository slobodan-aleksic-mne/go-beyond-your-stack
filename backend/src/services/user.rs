//! `UserService`: create a profile from the onboarding draft, read it with its header facts,
//! rename it or change its home stack (routes 13–15).

use std::sync::Arc;

use crate::domain::graph::SkillGraph;
use crate::domain::onboarding_check::{Draft, check_draft};
use crate::domain::stack_catalog::StackCatalog;
use crate::domain::user::{self, HOME_STACK_MAX};
use crate::domain::user_skill::with_parents;
use crate::domain::{FieldErrors, SessionToken, User, UserId, UserSettings};
use crate::ports::{JobTitleRepository, SkillRepository, UserRepository, UserSkillRepository};
use crate::services::{LearnedService, ProjectSkillService, ServiceError, ServiceResult};

mod profile;

pub use profile::{UserChange, UserProfile};

/// The profile use cases.
#[derive(Debug)]
pub struct UserService {
    users: Arc<dyn UserRepository>,
    user_skills: Arc<dyn UserSkillRepository>,
    skills: Arc<dyn SkillRepository>,
    titles: Arc<dyn JobTitleRepository>,
    catalog: Arc<StackCatalog>,
    projects: Arc<ProjectSkillService>,
    learned: Arc<LearnedService>,
}

impl UserService {
    /// A service over the given repositories, the role titles, the stack catalog,
    /// the project suggestions and what the paths taught.
    #[must_use]
    pub fn new(
        users: Arc<dyn UserRepository>,
        user_skills: Arc<dyn UserSkillRepository>,
        skills: Arc<dyn SkillRepository>,
        titles: Arc<dyn JobTitleRepository>,
        catalog: Arc<StackCatalog>,
        projects: Arc<ProjectSkillService>,
        learned: Arc<LearnedService>,
    ) -> Self {
        Self {
            users,
            user_skills,
            skills,
            titles,
            catalog,
            projects,
            learned,
        }
    }

    /// Saves the onboarding draft: the profile, its skills with the parents they build on and, when one is picked, its first
    /// goal, under the wizard's own rules (`check_draft`). 404 for a skill the graph lacks, 422
    /// for invalid fields (the 404 is checked first). The home stack is stored as its chain's
    /// label. The browser holding `token` is signed in as the new user.
    pub async fn create(&self, draft: Draft, token: &SessionToken) -> ServiceResult<UserProfile> {
        let graph = SkillGraph::new(self.skills.graph(None).await?);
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
        let skills = with_parents(&graph, &draft.skills);
        let start = match checked.goal {
            Some(goal) => {
                let have = skills.iter().map(|s| s.skill_id).collect();
                Some((self.projects.start(goal, &have, settings.ai_assistance)).await?)
            }
            None => None,
        };
        self.users
            .create(&user, &settings, &skills, start.as_ref(), token)
            .await?;
        self.get(user.id).await
    }

    /// The profile header; 404 for an unknown user.
    pub async fn get(&self, id: UserId) -> ServiceResult<UserProfile> {
        let user = self.users.get(id).await?;
        let skills = self.user_skills.list(id).await?;
        let learned = self.learned.get(id).await?;
        Ok(UserProfile {
            facts: user::facts(&user, &skills, learned.skills.len()),
            tagline: user::tagline(learned.aim.as_ref()),
            badges: learned.badges,
            to_earn: learned.to_earn,
            is_learning: learned.is_learning,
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

    /// Resets the demo profile to the demo data.
    pub async fn reset_demo(&self) -> ServiceResult<()> {
        Ok(self.users.reset_demo().await?)
    }
}
