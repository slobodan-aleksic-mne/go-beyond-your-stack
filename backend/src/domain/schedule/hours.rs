//! The hours the study plan counts: what is left, and what was done since it started.

use crate::domain::SkillId;
use crate::domain::stack_plan::steps::Step;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::steps::tests::sample;

    #[test]
    fn plan_hours_count_the_ticked_share_and_what_was_finished_since() {
        let steps = sample();
        let since = [steps[0].skill_id];
        assert_eq!(plan_hours(&steps, 1, 0.5, &since), (20.0, 12.0));
        assert_eq!(plan_hours(&steps, 1, 0.0, &[]), (24.0, 0.0));
        assert_eq!(plan_hours(&steps, 5, 0.5, &[]), (0.0, 0.0));
    }
}
