//! The hours the study plan counts: what is left, and what was done since it started.

use crate::domain::stack_plan::Trail;
use crate::domain::stack_plan::steps::Step;
use crate::domain::{SkillId, StudyTime};

/// The study plan's hours: `(left, done_since)`. `ticked` is how many of how
/// many exercise items of the current step are done; `finished_since` the skills finished since the plan started.
#[must_use]
pub fn plan_hours(
    trail: &Trail,
    (ticked, items): (usize, usize),
    finished_since: &[SkillId],
) -> (StudyTime, StudyTime) {
    let current = (trail.current()).map_or(StudyTime::ZERO, |s| s.time().share(ticked, items));
    let open: StudyTime = trail.ahead().iter().map(Step::time).sum();
    let since: StudyTime = (trail.finished().iter())
        .filter(|s| finished_since.contains(&s.skill_id))
        .map(Step::time)
        .sum();
    (open.minus(current), since + current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::steps::tests::sample;

    #[test]
    fn plan_hours_count_the_ticked_share_and_what_was_finished_since() {
        let at = |done| Trail::new(sample(), done);
        let hours = |left, since| (StudyTime::from_hours(left), StudyTime::from_hours(since));
        let since = [sample()[0].skill_id];
        assert_eq!(plan_hours(&at(1), (1, 2), &since), hours(20, 12));
        assert_eq!(plan_hours(&at(1), (0, 2), &[]), hours(24, 0));
        assert_eq!(plan_hours(&at(5), (1, 2), &[]), hours(0, 0));
    }
}
