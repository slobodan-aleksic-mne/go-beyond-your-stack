//! One goal as the user sees it now: the plan as edited and fitted, its steps, how far the
//! path got and its versions.

use crate::domain::graph::SkillGraph;
use crate::domain::stack_plan::StackPlan;
use crate::domain::stack_plan::edits::GapEdits;
use crate::domain::stack_plan::fit::Have;
use crate::domain::stack_plan::steps::Step;
use crate::domain::{User, UserGoal, UserPath, UserSkill};

/// One goal as the user sees it now.
#[derive(Debug, Clone)]
pub struct Journey {
    /// The user.
    pub user: User,
    /// The goal.
    pub goal: UserGoal,
    /// The plan with the gap's edits, fitted to what the user knows.
    pub plan: StackPlan,
    /// The path steps of `plan`.
    pub steps: Vec<Step>,
    /// How many leading steps are done.
    pub done: usize,
    /// The current step has exercise items ticked.
    pub started: bool,
    /// The path versions, oldest first (none before the path is built).
    pub versions: Vec<UserPath>,
    /// The gap's edits.
    pub edits: GapEdits,
    /// What the user knows before this goal: profile skills and other finished goals' skills.
    pub have: Have,
    /// The profile.
    pub profile: Vec<UserSkill>,
    /// Study hours a week.
    pub per_week: f32,
    /// Every stored skill.
    pub graph: SkillGraph,
}

impl Journey {
    /// A path version exists.
    #[must_use]
    pub fn is_built(&self) -> bool {
        !self.versions.is_empty()
    }

    /// The latest version's number (0 before the path is built).
    #[must_use]
    pub fn version(&self) -> u32 {
        self.versions.last().map_or(0, |v| v.number)
    }

    /// Every step is done.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.is_built() && self.done >= self.steps.len()
    }
}
