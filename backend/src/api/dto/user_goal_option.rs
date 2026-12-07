//! DTOs for `/api/v1/users/{user_id}/goal-options` (route 38).

use serde::Serialize;
use ts_rs::TS;

use crate::api::dto::home_stack::StackOption;
use crate::services::user_goal_option::GoalOptions;

/// What the goal picker offers the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserGoalOptionList {
    /// Every goal stack, nearest first, each language followed by its frameworks.
    pub stacks: Vec<StackOption>,
    /// Ideas for the project field.
    pub project_examples: Vec<String>,
    /// The user's home stack ("" without one).
    pub home_stack: String,
}

impl From<GoalOptions> for UserGoalOptionList {
    fn from(options: GoalOptions) -> Self {
        Self {
            stacks: options.stacks.into_iter().map(StackOption::from).collect(),
            project_examples: options.project_examples,
            home_stack: options.home_stack,
        }
    }
}
