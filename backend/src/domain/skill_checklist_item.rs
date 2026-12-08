//! A step's exercise checklist: the items to tick before "Mark as done" unlocks, and what a
//! completion may do (only the current step, only with every item ticked).

use crate::domain::stack_plan::StackPlan;
use crate::domain::stack_plan::steps::Step;

/// The checklist as Progress shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checklist {
    /// One flag per item.
    pub checked: Vec<bool>,
    /// "2 / 3".
    pub count_text: String,
    /// Every item is ticked.
    pub can_mark_done: bool,
}

/// Why a completion is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CompletionError {
    /// Another step is current, or none (409).
    #[error("This step is not the current one any more. Showing the latest.")]
    NotCurrent,
    /// Items are left (422).
    #[error("Finish the exercise first.")]
    Unfinished,
}

/// The exercise items of `step` (the capstone's come from the plan).
#[must_use]
pub fn items_of<'a>(plan: &'a StackPlan, step: &'a Step) -> &'a [String] {
    step.skill
        .as_ref()
        .map_or(&plan.capstone.items, |s| &s.exercise.items)
}

/// The checklist of `count` items with `ticked` (item indexes) done.
#[must_use]
pub fn checklist(count: usize, ticked: &[u8]) -> Checklist {
    let checked: Vec<bool> = (0..count)
        .map(|i| ticked.iter().any(|t| usize::from(*t) == i))
        .collect();
    let done = checked.iter().filter(|c| **c).count();
    Checklist {
        count_text: format!("{done} / {count}"),
        can_mark_done: done == count,
        checked,
    }
}

/// The step to mark done for `skill`: the `current` one, once its checklist is complete.
pub fn may_complete<'a>(
    current: Option<&'a Step>,
    skill: crate::domain::SkillId,
    list: &Checklist,
) -> Result<&'a Step, CompletionError> {
    match current {
        Some(step) if step.skill_id == skill && list.can_mark_done => Ok(step),
        Some(step) if step.skill_id == skill => Err(CompletionError::Unfinished),
        _ => Err(CompletionError::NotCurrent),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::steps::tests::sample;
    use crate::domain::stack_plan::tests::plan;

    #[test]
    fn the_checklist_counts_ticked_items() {
        let list = checklist(3, &[0, 2]);
        assert_eq!(list.checked, [true, false, true]);
        assert_eq!(
            (list.count_text.as_str(), list.can_mark_done),
            ("2 / 3", false)
        );
        assert!(checklist(2, &[1, 0]).can_mark_done);
    }

    #[test]
    fn only_the_current_finished_step_completes() {
        let steps = sample();
        let full = checklist(1, &[0]);
        let open = checklist(1, &[]);
        assert_eq!(
            may_complete(Some(&steps[0]), steps[0].skill_id, &full),
            Ok(&steps[0])
        );
        assert_eq!(
            may_complete(Some(&steps[0]), steps[0].skill_id, &open),
            Err(CompletionError::Unfinished)
        );
        assert_eq!(
            may_complete(Some(&steps[0]), steps[1].skill_id, &full),
            Err(CompletionError::NotCurrent)
        );
        assert_eq!(
            may_complete(None, steps[0].skill_id, &full),
            Err(CompletionError::NotCurrent)
        );
    }

    #[test]
    fn the_capstone_takes_the_plan_items() {
        let p = plan(Vec::new());
        let steps = sample();
        assert_eq!(items_of(&p, &steps[3]), ["It runs"]);
        assert_eq!(
            items_of(&p, &steps[0]),
            steps[0].skill.as_ref().unwrap().exercise.items
        );
    }
}
