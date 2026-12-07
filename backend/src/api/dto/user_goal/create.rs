//! The request of route 37: the goal picked (`GoalChoice` in the client).

use serde::Deserialize;
use ts_rs::TS;

use crate::domain::user_goal::GoalChoice;

/// The goal picked: a stack, a role in a stack, or a project (`GoalChoice` in the client).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum UserGoalCreate {
    /// A goal stack.
    Stack {
        /// The goal stack's value.
        stack_id: String,
    },
    /// A general role in a goal stack.
    Role {
        /// The role's title.
        role_id: String,
        /// The goal stack.
        stack_id: Option<String>,
    },
    /// A project built with a goal stack.
    Project {
        /// What the project is.
        description: String,
        /// The goal stack.
        stack_id: Option<String>,
    },
}

impl From<UserGoalCreate> for GoalChoice {
    fn from(body: UserGoalCreate) -> Self {
        match body {
            UserGoalCreate::Stack { stack_id } => Self::Stack { stack: stack_id },
            UserGoalCreate::Role { role_id, stack_id } => Self::Role {
                role: role_id,
                stack: stack_id,
            },
            UserGoalCreate::Project {
                description,
                stack_id,
            } => Self::Project {
                description,
                stack: stack_id,
            },
        }
    }
}
