//! What the goal picker sends, checked against the stack catalog and the role titles: a stack,
//! a general role done in a stack, or a project built with a stack.

use crate::domain::stack_catalog::{StackCatalog, goal_label};
use crate::domain::validation::{DESCRIPTION_MAX, FieldErrors};
use crate::domain::{GoalKind, NewGoal};

/// The longest goal title; a project's longer description is cut for its title.
pub const TITLE_MAX: usize = 120;

/// The stack a project without one is built with: the challenge's demo stack.
pub const PROJECT_STACK: &str = "elixir";

/// One choice in the goal picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GoalChoice {
    /// A goal stack ("rust", "g-python-django").
    Stack {
        /// The goal stack's value.
        stack: String,
    },
    /// A general role ("Backend Engineer") in a goal stack.
    Role {
        /// The role's title.
        role: String,
        /// The goal stack; required.
        stack: Option<String>,
    },
    /// A project, built with a goal stack (Elixir / Phoenix when none is picked).
    Project {
        /// What the project is.
        description: String,
        /// The goal stack.
        stack: Option<String>,
    },
}

impl GoalChoice {
    /// The kind of goal picked, whether or not it resolves.
    #[must_use]
    pub fn kind(&self) -> GoalKind {
        match self {
            Self::Stack { .. } => GoalKind::Stack,
            Self::Role { .. } => GoalKind::Role,
            Self::Project { .. } => GoalKind::Project,
        }
    }

    /// The goal this choice stores; 422 with a field message for an unknown stack or role or an
    /// empty or overlong description. `roles` are the general titles.
    pub fn resolve(
        &self,
        catalog: &StackCatalog,
        roles: &[String],
    ) -> Result<NewGoal, FieldErrors> {
        let mut errors = FieldErrors::default();
        let label = |key: &str| {
            catalog
                .plans
                .contains_key(key)
                .then(|| goal_label(&catalog.plans, key))
        };
        let goal = match self {
            Self::Stack { stack } => label(stack).map(|title| NewGoal {
                kind: GoalKind::Stack,
                title,
                stack: stack.clone(),
                role: None,
                description: None,
            }),
            Self::Role { role, stack } => {
                if !roles.contains(role) {
                    errors.add("goal", "Pick a role from the list.");
                }
                let stack = stack.as_deref().unwrap_or_default();
                label(stack).map(|label| NewGoal {
                    kind: GoalKind::Role,
                    title: format!("{role} · {label}"),
                    stack: stack.to_owned(),
                    role: Some(role.clone()),
                    description: None,
                })
            }
            Self::Project { description, stack } => {
                let description = description.trim();
                errors.text("description", description, DESCRIPTION_MAX);
                let stack = stack.as_deref().unwrap_or(PROJECT_STACK);
                label(stack).map(|_| NewGoal {
                    kind: GoalKind::Project,
                    title: description.chars().take(TITLE_MAX).collect(),
                    stack: stack.to_owned(),
                    role: None,
                    description: Some(description.to_owned()),
                })
            }
        };
        if goal.is_none() {
            errors.add("goal", "Pick a stack from the list.");
        }
        errors.finish()?;
        goal.ok_or_else(FieldErrors::default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_knows_its_kind() {
        let stack = GoalChoice::Stack {
            stack: "rust".into(),
        };
        let role = GoalChoice::Role {
            role: "x".into(),
            stack: None,
        };
        let project = GoalChoice::Project {
            description: "x".into(),
            stack: None,
        };
        let kinds = [stack.kind(), role.kind(), project.kind()];
        assert_eq!(kinds, [GoalKind::Stack, GoalKind::Role, GoalKind::Project]);
    }
}
