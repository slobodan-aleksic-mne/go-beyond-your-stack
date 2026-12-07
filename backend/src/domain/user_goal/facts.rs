//! What a goal card is built from, and the numbers it shows: weeks left and percent done.

use crate::domain::stack_plan::StackPlan;
use crate::domain::stack_plan::steps::Step;
use crate::domain::{NewGoal, StackDistance};

/// What the card is built from.
#[derive(Debug, Clone, Copy)]
pub struct CardFacts<'a> {
    /// The goal.
    pub goal: &'a NewGoal,
    /// Its plan, edited and fitted.
    pub plan: &'a StackPlan,
    /// The plan's steps.
    pub steps: &'a [Step],
    /// Leading steps done.
    pub done: usize,
    /// The latest path version; 0 before the path is built.
    pub version: u32,
    /// Study hours a week.
    pub per_week: f32,
    /// From the home stack.
    pub distance: Option<StackDistance>,
}

/// "about 3 weeks" for `hours` at `per_week` hours a week (at least one week).
#[must_use]
pub fn weeks_text(hours: u32, per_week: f32) -> String {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    let weeks = ((hours as f32 / per_week.max(0.5)).ceil() as u32).max(1);
    let noun = if weeks == 1 { "week" } else { "weeks" };
    format!("about {weeks} {noun}")
}

/// The percent `part` is of `whole` (0 for an empty whole).
pub(super) fn percent(part: usize, whole: usize) -> u8 {
    #[allow(clippy::cast_possible_truncation)]
    (part * 100 + whole / 2)
        .checked_div(whole)
        .map_or(0, |p| p as u8)
}
