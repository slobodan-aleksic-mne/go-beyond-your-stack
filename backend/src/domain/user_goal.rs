//! A user's goal: a stack ("rust"), a general role done in a stack, or a project built with a
//! stack. Every goal resolves to one plan key of the stack catalog. One goal is active; a
//! finished one stays the latest until the next goal is chosen.

use std::{fmt, str::FromStr};

use chrono::{DateTime, Utc};

use crate::domain::{UserGoalId, UserId};

pub mod card;
pub mod carry;
pub mod choice;
pub mod facts;
pub mod finished;
pub mod offer;

pub use card::{CardAction, GoalCard, goal_card};
pub use carry::{CarryOver, carry_over};
pub use choice::{GoalChoice, PROJECT_STACK};
pub use facts::{CardFacts, weeks_text};
pub use finished::GoalFinished;
pub use offer::{HomeStackOffer, PROJECT_EXAMPLES};

/// What the goal aims at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GoalKind {
    /// A new stack or language.
    Stack,
    /// A general role ("Backend Engineer") in a stack.
    Role,
    /// A project built with a stack.
    Project,
}

impl GoalKind {
    /// The text stored in `user_goals.kind` and sent as `type`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stack => "stack",
            Self::Role => "role",
            Self::Project => "project",
        }
    }
}

/// Text that names no [`GoalKind`].
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("unknown goal kind: {0}")]
pub struct UnknownGoalKind(pub String);

impl FromStr for GoalKind {
    type Err = UnknownGoalKind;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        [Self::Stack, Self::Role, Self::Project]
            .into_iter()
            .find(|k| k.as_str() == text)
            .ok_or_else(|| UnknownGoalKind(text.to_owned()))
    }
}

impl fmt::Display for GoalKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A goal as chosen and checked, before it is stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewGoal {
    /// What it aims at.
    pub kind: GoalKind,
    /// "Elixir / Phoenix", "Backend Engineer · Python / Django", or the project's description.
    pub title: String,
    /// The plan key in the stack catalog.
    pub stack: String,
    /// The general role, for a role goal.
    pub role: Option<String>,
    /// The project's description, for a project goal.
    pub description: Option<String>,
}

/// A stored goal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserGoal {
    /// Its id.
    pub id: UserGoalId,
    /// Whose goal it is.
    pub user: UserId,
    /// What was chosen.
    pub goal: NewGoal,
    /// The current goal (also while just finished).
    pub is_active: bool,
    /// When its last step was done.
    pub finished_at: Option<DateTime<Utc>>,
}

impl UserGoal {
    /// Active and not finished: Gap, Path and Progress follow it.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.is_active && self.finished_at.is_none()
    }

    /// Whether choosing `other` means this same goal (a switch back resumes it).
    #[must_use]
    pub fn is_same(&self, other: &NewGoal) -> bool {
        self.goal == *other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_round_trip_through_text() {
        for kind in [GoalKind::Stack, GoalKind::Role, GoalKind::Project] {
            assert_eq!(kind.as_str().parse::<GoalKind>(), Ok(kind));
            assert_eq!(kind.to_string(), kind.as_str());
        }
        assert_eq!(
            "job".parse::<GoalKind>().unwrap_err().to_string(),
            "unknown goal kind: job"
        );
    }

    #[test]
    fn a_finished_goal_is_not_open() {
        let goal = NewGoal {
            kind: GoalKind::Stack,
            title: "Rust".into(),
            stack: "rust-lang".into(),
            role: None,
            description: None,
        };
        let mut stored = UserGoal {
            id: UserGoalId::new(),
            user: UserId::new(),
            goal: goal.clone(),
            is_active: true,
            finished_at: None,
        };
        assert!(stored.is_open() && stored.is_same(&goal));
        stored.finished_at = Some(Utc::now());
        assert!(!stored.is_open());
    }
}
