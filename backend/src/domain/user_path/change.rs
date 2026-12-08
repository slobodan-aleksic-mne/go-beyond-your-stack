//! The versions a path saves: version 1 from the gap, then one per gap edit, each with what it
//! meant for the user at that moment (finished steps kept, hours, what comes next).

use super::{NewPath, PathChangeKind, PathDiff, PathStepRow};
use crate::domain::StudyTime;
use crate::domain::stack_plan::Trail;
use crate::domain::stack_plan::steps::Step;
use crate::domain::user_gap_item::GapMove;

/// Study hours of `steps`.
#[must_use]
pub fn hours_of(steps: &[Step]) -> u32 {
    steps.iter().map(|s| u32::from(s.hours)).sum()
}

/// The steps as a version stores them.
fn rows(steps: &[Step]) -> Vec<PathStepRow> {
    steps
        .iter()
        .map(|s| PathStepRow {
            skill_id: s.skill_id,
            target: s.target,
            tier: s.tier,
            hours: s.hours,
            why: s.skill.as_ref().map_or_else(
                || "Brings every step together.".to_owned(),
                |k| k.why.clone(),
            ),
        })
        .collect()
}

/// Version 1, built from the gap.
#[must_use]
pub fn first_version(steps: &[Step]) -> NewPath {
    let names: Vec<&str> = steps.iter().map(|s| s.short.as_str()).collect();
    NewPath {
        reason: "built from your gap".into(),
        steps: rows(steps),
        diff: PathDiff {
            change: PathChangeKind::First,
            names: names.join(", "),
            hours: i32::try_from(hours_of(steps)).unwrap_or(i32::MAX),
            kept: Vec::new(),
            lines: Vec::new(),
            place: "on the gap page".into(),
        },
        finish: None,
    }
}

/// "+6 h" or "−4 h".
#[must_use]
pub fn signed_hours(hours: i32) -> String {
    let sign = if hours >= 0 { "+" } else { "−" };
    format!("{sign}{} h", hours.unsigned_abs())
}

/// "about 3 weeks" for `time` at `per_week` a week (at least one week).
#[must_use]
pub fn weeks_text(time: StudyTime, per_week: StudyTime) -> String {
    let weeks = time.weeks(per_week).max(1);
    let noun = if weeks == 1 { "week" } else { "weeks" };
    format!("about {weeks} {noun}")
}

/// The version an add or remove of `names` saves: `before` and `after` are the steps around
/// it; the finished ones stay first.
#[must_use]
pub fn next_version(
    before: &[Step],
    after: &Trail,
    change: GapMove,
    names: &str,
    per_week: StudyTime,
) -> NewPath {
    let hours = i64::from(hours_of(after.all())) - i64::from(hours_of(before));
    let hours = i32::try_from(hours).unwrap_or(0);
    let left = hours_of(after.ahead());
    let kept: Vec<String> = (after.finished().iter()).map(|s| s.short.clone()).collect();
    let first = match kept.len() {
        0 => "Nothing finished yet, so nothing is lost".to_owned(),
        1 => "Your 1 finished step stays done".to_owned(),
        n => format!("Your {n} finished steps stay done"),
    };
    let time = if after.is_complete() {
        "nothing left to learn".to_owned()
    } else {
        let weeks = weeks_text(StudyTime::from_hours(left), per_week);
        format!("{left} h left, {weeks}")
    };
    let next = after.current().map_or_else(
        || "Every step is done".to_owned(),
        |s| format!("Next step: {}", s.name),
    );
    NewPath {
        reason: "you changed your gap".into(),
        steps: rows(after.all()),
        diff: PathDiff {
            change: match change {
                GapMove::Add => PathChangeKind::Add,
                GapMove::Remove => PathChangeKind::Remove,
            },
            names: names.to_owned(),
            hours,
            kept,
            lines: vec![
                first,
                format!("{} · {time}", signed_hours(hours)),
                next,
                "Your skill levels change only when you set them".into(),
            ],
            place: "on the gap page".into(),
        },
        finish: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::steps::tests::sample;

    #[test]
    fn version_one_lists_every_step_and_its_hours() {
        let steps = sample();
        let first = first_version(&steps);
        assert_eq!(first.diff.change, PathChangeKind::First);
        assert_eq!(first.diff.names, "a, b, c, the capstone, late");
        assert_eq!(first.diff.hours, i32::try_from(hours_of(&steps)).unwrap());
        assert_eq!(first.steps[3].why, "Brings every step together.");
        assert_eq!(
            (signed_hours(6), signed_hours(-4)),
            ("+6 h".into(), "−4 h".into())
        );
    }

    #[test]
    fn a_new_version_says_what_stays_done_and_what_comes_next() {
        let steps = sample();
        let week = StudyTime::from_hours(10);
        let lines = |done| {
            let after = Trail::new(steps[1..].to_vec(), done);
            next_version(&steps, &after, GapMove::Remove, "a", week)
                .diff
                .lines
        };
        assert_eq!(lines(0)[0], "Nothing finished yet, so nothing is lost");
        assert_eq!(lines(1)[0], "Your 1 finished step stays done");
        assert_eq!(lines(2)[0], "Your 2 finished steps stay done");
        assert_eq!(lines(2)[2], "Next step: Build it");
        assert!(lines(2)[1].contains(" h left, about "));
        assert!(lines(4)[1].ends_with(" · nothing left to learn"));
        assert_eq!(lines(4)[2], "Every step is done");
        let add = next_version(
            &steps[1..],
            &Trail::new(steps.clone(), 0),
            GapMove::Add,
            "a",
            week,
        );
        assert_eq!(add.diff.change, PathChangeKind::Add);
        assert!(add.diff.hours > 0);
        let removed = next_version(
            &steps,
            &Trail::new(steps[1..].to_vec(), 0),
            GapMove::Remove,
            "a",
            week,
        );
        assert_eq!(removed.diff.change, PathChangeKind::Remove);
        assert!(removed.diff.lines[1].starts_with('−'));
    }
}
