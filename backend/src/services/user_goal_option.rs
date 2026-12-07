//! `UserGoalOptionService`: what the goal picker offers a user (route 38): the goal stacks
//! measured from their home stack, project ideas and the home stack itself.

use std::sync::Arc;

use crate::domain::UserId;
use crate::domain::stack_catalog::{StackCatalog, StackChoice};
use crate::domain::user_goal::PROJECT_EXAMPLES;
use crate::ports::UserRepository;
use crate::services::ServiceResult;

/// The goal picker's options.
#[derive(Debug, Clone)]
pub struct GoalOptions {
    /// Every goal stack, nearest first.
    pub stacks: Vec<StackChoice>,
    /// Ideas for the project field.
    pub project_examples: Vec<String>,
    /// The user's home stack ("" without one).
    pub home_stack: String,
}

/// The goal option use case.
#[derive(Debug)]
pub struct UserGoalOptionService {
    users: Arc<dyn UserRepository>,
    catalog: Arc<StackCatalog>,
}

impl UserGoalOptionService {
    /// A service over the users and the stack catalog.
    #[must_use]
    pub fn new(users: Arc<dyn UserRepository>, catalog: Arc<StackCatalog>) -> Self {
        Self { users, catalog }
    }

    /// The options for `user`; 404 for an unknown user.
    pub async fn list(&self, user: UserId) -> ServiceResult<GoalOptions> {
        let home_stack = self.users.get(user).await?.home_stack.unwrap_or_default();
        Ok(GoalOptions {
            stacks: self.catalog.goal_choices(&home_stack),
            project_examples: PROJECT_EXAMPLES.map(str::to_owned).to_vec(),
            home_stack,
        })
    }
}
