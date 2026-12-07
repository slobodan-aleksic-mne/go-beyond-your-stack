//! The Progress check of a path: the step to do now with its exercise, the steps after it,
//! what the last finished step did, the level check, the version history and the stats.

use crate::domain::SkillId;
use crate::domain::stack_plan::steps::Step;

pub mod change;
mod check;
mod done;
pub mod steps;
pub mod versions;

pub use change::path_change;
pub use check::{LevelCheck, QuizOffer, level_check};
pub use done::{DoneBanner, LevelChange, done_banner, level_changes};
pub use steps::{after_steps, next_step};
pub use versions::{DiffRow, VersionDiff, version_diffs};

/// The step to do now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextStep {
    /// Its skill.
    pub skill_id: SkillId,
    /// Its name.
    pub name: String,
    /// "Tier 2 · Core · 6 h · +60 XP · Lv 1 → 3".
    pub meta: String,
    /// "Ready now" or "In progress".
    pub pill: String,
    /// Why it comes now.
    pub why: String,
    /// What to build.
    pub prompt: String,
    /// The checks that unlock "Mark as done".
    pub items: Vec<String>,
}

/// A step after the current one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AfterStep {
    /// Its skill.
    pub skill_id: SkillId,
    /// Its name.
    pub name: String,
    /// "Unlocks after Ecto · 6 h".
    pub note: String,
}

/// The numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stats {
    /// Finished steps.
    pub steps_done: usize,
    /// Every step.
    pub steps_total: usize,
    /// "12 of 46 h".
    pub hours_text: String,
    /// XP earned.
    pub xp_earned: u32,
    /// XP of every step.
    pub xp_total: u32,
}

/// The numbers after `done` of `steps`.
#[must_use]
pub fn stats_of(steps: &[Step], done: usize) -> Stats {
    let hours = |s: &[Step]| s.iter().map(|x| u32::from(x.hours)).sum::<u32>();
    let xp = |s: &[Step]| s.iter().map(Step::xp).sum::<u32>();
    let finished = &steps[..done.min(steps.len())];
    Stats {
        steps_done: finished.len(),
        steps_total: steps.len(),
        hours_text: format!("{} of {} h", hours(finished), hours(steps)),
        xp_earned: xp(finished),
        xp_total: xp(steps),
    }
}

/// The study plan's hours: `(left, done_since)`. `share` is the current step's ticked share
/// (0–1); `finished_since` the skills finished since the plan started.
#[must_use]
pub fn plan_hours(
    steps: &[Step],
    done: usize,
    share: f32,
    finished_since: &[SkillId],
) -> (f32, f32) {
    let current = steps.get(done).map_or(0.0, |s| f32::from(s.hours) * share);
    let open: f32 = steps.iter().skip(done).map(|s| f32::from(s.hours)).sum();
    let since: f32 = (steps.iter().take(done))
        .filter(|s| finished_since.contains(&s.skill_id))
        .map(|s| f32::from(s.hours))
        .sum();
    (open - current, since + current)
}

/// `part` of `whole` in percent, rounded.
#[must_use]
pub fn percent(part: u64, whole: u64) -> u32 {
    u32::try_from((part * 100 + whole / 2).checked_div(whole).unwrap_or(0)).unwrap_or(100)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::domain::stack_plan::steps::tests::sample;

    #[test]
    fn stats_count_the_finished_steps_and_their_xp() {
        let steps = sample();
        let s = stats_of(&steps, 2);
        assert_eq!((s.steps_done, s.steps_total), (2, 5));
        assert_eq!(s.hours_text, "16 of 32 h");
        assert_eq!((s.xp_earned, s.xp_total), (160, 320));
        assert_eq!(stats_of(&steps, 99).steps_done, 5, "never past the end");
    }

    #[test]
    fn plan_hours_count_the_ticked_share_and_what_was_finished_since() {
        let steps = sample();
        let since = [steps[0].skill_id];
        assert_eq!(plan_hours(&steps, 1, 0.5, &since), (20.0, 12.0));
        assert_eq!(plan_hours(&steps, 1, 0.0, &[]), (24.0, 0.0));
        assert_eq!(plan_hours(&steps, 5, 0.5, &[]), (0.0, 0.0));
    }

    #[test]
    fn percent_rounds_and_survives_an_empty_whole() {
        assert_eq!((percent(1, 3), percent(2, 3), percent(0, 0)), (33, 67, 0));
    }
}
