//! The dry run of a goal switch: what the next path keeps, adds and puts aside. Nothing is
//! deleted: the current path is saved and comes back on a switch back.

use crate::domain::StudyTime;
use crate::domain::stack_plan::Trail;
use crate::domain::stack_plan::steps::Step;
use crate::views::user_gap_preview::PathChange;

mod change;

use change::switch_change;

/// What a preview line says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    /// Finished work that stays.
    Kept,
    /// What starts.
    Add,
    /// What is put aside.
    Remove,
    /// Where the current path goes.
    History,
}

/// One goal's path as the preview sees it.
#[derive(Debug, Clone, Copy)]
pub struct PreviewSide<'a> {
    /// "Elixir / Phoenix".
    pub title: &'a str,
    /// Its steps, capstone included.
    pub trail: &'a Trail,
    /// Its latest version; 0 before it is built.
    pub version: u32,
}

/// The preview of a switch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoalPreview {
    /// The goal is the current one: nothing changes.
    pub is_current: bool,
    /// "starts a new path", "comes back at version 2".
    pub version_text: String,
    /// The lines.
    pub rows: Vec<(RowKind, String)>,
    /// The same as chips; `None` for the current goal.
    pub change: Option<PathChange>,
}

/// The short names of `steps`.
pub(crate) fn shorts(steps: &[Step]) -> Vec<String> {
    steps.iter().map(|s| s.short.clone()).collect()
}

/// Switching from `current` (none, or not built) to `target`.
#[must_use]
pub fn goal_preview(
    is_current: bool,
    current: Option<PreviewSide<'_>>,
    target: PreviewSide<'_>,
    per_week: StudyTime,
) -> GoalPreview {
    let built = current.filter(|c| c.version > 0);
    if is_current {
        let version_text = match target.version {
            0 => "your current goal".to_owned(),
            v => format!("version {v}"),
        };
        return GoalPreview {
            is_current,
            version_text,
            rows: Vec::new(),
            change: None,
        };
    }
    let mut rows = Vec::new();
    let version_text = if target.version > 0 {
        rows.extend(
            shorts(target.trail.finished())
                .into_iter()
                .map(|s| (RowKind::Kept, format!("{s} stays done"))),
        );
        rows.push((
            RowKind::Add,
            format!(
                "Your path for “{}” comes back where you left it.",
                target.title
            ),
        ));
        format!("comes back at version {}", target.version)
    } else if built.is_none() {
        rows.push((
            RowKind::Add,
            "Starts your first path. You review its skills on the Gap page.".to_owned(),
        ));
        "starts your first path".to_owned()
    } else {
        let skills = (target.trail.all().iter())
            .filter(|s| s.skill.is_some())
            .count();
        rows.push((
            RowKind::Add,
            format!(
                "Starts a {} path: {skills} skills and a capstone.",
                target.title
            ),
        ));
        "starts a new path".to_owned()
    };
    if let Some(c) = built {
        let open = c.trail.ahead().len();
        rows.push((
            RowKind::Remove,
            format!("{open} open steps of {} are put aside", c.title),
        ));
        rows.push((
            RowKind::History,
            format!("Your {} path is saved; switch back to resume it.", c.title),
        ));
    }
    let change = switch_change(current, target, per_week);
    GoalPreview {
        is_current,
        version_text,
        rows,
        change: Some(change),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::steps::tests::sample;

    /// The side "A" at version 1.
    fn side(trail: &Trail) -> PreviewSide<'_> {
        PreviewSide {
            title: "A",
            trail,
            version: 1,
        }
    }

    #[test]
    fn one_step_left_is_one_step() {
        let trail = Trail::new(sample(), 4);
        let p = goal_preview(false, None, side(&trail), StudyTime::from_hours(10));
        assert!(p.change.unwrap().ahead.starts_with("1 step ·"));
    }

    #[test]
    fn a_skill_on_both_paths_is_not_named_twice() {
        let (steps, week) = (sample(), StudyTime::from_hours(10));
        let (last, rest) = steps.split_last().unwrap();
        let path = Trail::new(steps.clone(), 2);
        let same = goal_preview(false, Some(side(&path)), side(&path), week);
        let change = same.change.unwrap();
        assert_eq!(change.kept, shorts(&steps[..2]));
        assert_eq!((change.added.len(), change.removed.len()), (0, 0));
        // The target lacks the last step: only that one is put aside.
        let shorter = Trail::new(rest.to_vec(), 2);
        let change = goal_preview(false, Some(side(&path)), side(&shorter), week).change;
        assert_eq!(change.unwrap().removed, [last.short.as_str()]);
    }
}
