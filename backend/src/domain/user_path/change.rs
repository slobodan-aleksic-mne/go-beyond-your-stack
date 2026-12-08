//! The versions a path saves: version 1 from the gap, then one per gap edit, each with what it
//! meant for the user at that moment (finished steps kept, hours, what comes next).

use super::{NewPath, PathChangeKind, PathDiff, PathStepRow};
use crate::domain::stack_plan::steps::Step;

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
    }
}

/// "+6 h" or "−4 h".
#[must_use]
pub fn signed_hours(hours: i32) -> String {
    let sign = if hours >= 0 { "+" } else { "−" };
    format!("{sign}{} h", hours.unsigned_abs())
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

/// The version an add or remove of `names` saves: `before` and `after` are the steps around
/// it, `done` the finished steps (they stay first).
#[must_use]
pub fn next_version(
    before: &[Step],
    after: &[Step],
    done: usize,
    add: bool,
    names: &str,
    per_week: f32,
) -> NewPath {
    let hours = i64::from(hours_of(after)) - i64::from(hours_of(before));
    let hours = i32::try_from(hours).unwrap_or(0);
    let left = hours_of(after.get(done..).unwrap_or_default());
    let kept: Vec<String> = after.iter().take(done).map(|s| s.short.clone()).collect();
    let first = match kept.len() {
        0 => "Nothing finished yet, so nothing is lost".to_owned(),
        1 => "Your 1 finished step stays done".to_owned(),
        n => format!("Your {n} finished steps stay done"),
    };
    let next = after.get(done).map_or_else(
        || "Every step is done".to_owned(),
        |s| format!("Next step: {}", s.name),
    );
    NewPath {
        reason: "you changed your gap".into(),
        steps: rows(after),
        diff: PathDiff {
            change: if add {
                PathChangeKind::Add
            } else {
                PathChangeKind::Remove
            },
            names: names.to_owned(),
            hours,
            kept,
            lines: vec![
                first,
                format!(
                    "{} · {left} h left, {}",
                    signed_hours(hours),
                    weeks_text(left, per_week)
                ),
                next,
                "Your skill levels change only when you set them".into(),
            ],
            place: "on the gap page".into(),
        },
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
        let lines = |done| {
            next_version(&steps, &steps[1..], done, false, "a", 10.0)
                .diff
                .lines
        };
        assert_eq!(lines(0)[0], "Nothing finished yet, so nothing is lost");
        assert_eq!(lines(1)[0], "Your 1 finished step stays done");
        assert_eq!(lines(2)[0], "Your 2 finished steps stay done");
        assert_eq!(lines(2)[2], "Next step: Build it");
        assert_eq!(lines(4)[2], "Every step is done");
        let add = next_version(&steps[1..], &steps, 0, true, "a", 10.0);
        assert_eq!(add.diff.change, PathChangeKind::Add);
        assert!(add.diff.hours > 0);
        let removed = next_version(&steps, &steps[1..], 0, false, "a", 10.0);
        assert_eq!(removed.diff.change, PathChangeKind::Remove);
        assert!(removed.diff.lines[1].starts_with('−'));
    }
}
