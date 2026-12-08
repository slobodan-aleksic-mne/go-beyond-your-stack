//! What the goal card says once the last step is done, and where Profile keeps the goal.

use crate::domain::stack_plan::steps::{Step, XP_PER_HOUR};
use crate::domain::{GoalKind, NewGoal};

/// A goal whose last step is done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoalFinished {
    /// "Rust / Axum is complete".
    pub title: String,
    /// "7 steps · 64 h · 640 XP. …".
    pub text: String,
    /// Where Profile keeps it.
    pub saved_in: String,
}

/// What the card says about a finished goal.
pub(super) fn finished_goal(goal: &NewGoal, steps: &[Step]) -> GoalFinished {
    let hours: u32 = steps.iter().map(|s| u32::from(s.hours)).sum();
    let saved = if goal.kind == GoalKind::Stack {
        "Stacks learned"
    } else {
        "Projects"
    };
    GoalFinished {
        title: format!("{} is complete", goal.title),
        text: format!(
            "{} steps · {hours} h · {} XP. Your levels are on Profile → Skills.",
            steps.len(),
            hours * XP_PER_HOUR
        ),
        saved_in: format!("Saved under Profile → Experience → {saved}."),
    }
}
