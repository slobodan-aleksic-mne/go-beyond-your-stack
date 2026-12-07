//! `UserService`: create a profile, read it with its header facts, rename it or change its home
//! stack (routes 13–15).

use std::sync::Arc;

use crate::domain::user::{self, HOME_STACK_MAX};
use crate::domain::user_skill::check_inputs;
use crate::domain::validation::NAME_MAX;
use crate::domain::{FieldErrors, User, UserFact, UserId, UserSettings, UserSkillInput};
use crate::ports::{SkillRepository, UserRepository, UserSkillRepository};
use crate::services::{ServiceError, ServiceResult};

/// A new profile as the onboarding wizard sends it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserInput {
    /// The user's name.
    pub name: String,
    /// The home stack chain; empty or `None` for a newcomer.
    pub home_stack: Option<String>,
    /// The skills the user already has.
    pub skills: Vec<UserSkillInput>,
}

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
}

impl UserService {
    /// A service over the given repositories.
    #[must_use]
    pub fn new(
        users: Arc<dyn UserRepository>,
        user_skills: Arc<dyn UserSkillRepository>,
        skills: Arc<dyn SkillRepository>,
    ) -> Self {
        Self {
            users,
            user_skills,
            skills,
        }
    }

    /// Saves a new profile with its skills; 422 for invalid fields, 404 for an unknown skill.
    pub async fn create(&self, input: UserInput) -> ServiceResult<UserProfile> {
        let mut errors = FieldErrors::default();
        errors.text("name", &input.name, NAME_MAX);
        let home_stack = home_stack(input.home_stack, &mut errors);
        check_inputs(&input.skills, &mut errors);
        errors.finish()?;
        let ids: Vec<_> = input.skills.iter().map(|s| s.skill_id).collect();
        if self.skills.existing(&ids).await?.len() < ids.len() {
            return Err(ServiceError::NotFound("skill"));
        }
        let user = User {
            id: UserId::new(),
            name: input.name.trim().to_owned(),
            home_stack,
        };
        let settings = UserSettings::default();
        self.users.create(&user, &settings, &input.skills).await?;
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
                user.home_stack = home_stack(stack, &mut errors);
                errors.finish()?;
            }
        }
        self.users.update(&user).await?;
        self.get(id).await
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

/// A trimmed home stack, `None` when blank; too long is a field error on `homeStack`.
fn home_stack(stack: Option<String>, errors: &mut FieldErrors) -> Option<String> {
    let stack = stack.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
    errors.optional_text("homeStack", stack.as_deref(), HOME_STACK_MAX);
    stack
}
