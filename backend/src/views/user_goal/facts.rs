//! What a goal card is built from.

use crate::domain::stack_plan::{StackPlan, Trail};
use crate::domain::{NewGoal, StackDistance, StudyTime};

/// What the card is built from.
#[derive(Debug, Clone, Copy)]
pub struct CardFacts<'a> {
    /// The goal.
    pub goal: &'a NewGoal,
    /// Its plan, edited and fitted.
    pub plan: &'a StackPlan,
    /// The plan's steps.
    pub trail: &'a Trail,
    /// The latest path version; 0 before the path is built.
    pub version: u32,
    /// Study time a week.
    pub per_week: StudyTime,
    /// From the home stack.
    pub distance: Option<StackDistance>,
}
