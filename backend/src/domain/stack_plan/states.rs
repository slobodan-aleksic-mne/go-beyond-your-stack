//! Each step's state: done before the steps done, the current one up next or in progress, the
//! rest locked with what unlocks them.

use super::steps::Step;

/// Where a step is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepStatus {
    /// Finished.
    Done,
    /// The current step, with exercise items ticked.
    InProgress,
    /// The current step, not started.
    UpNext,
    /// Waits for the steps before it.
    Locked,
}

/// A step with its state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepState {
    /// The step.
    pub step: Step,
    /// Its state.
    pub status: StepStatus,
    /// What unlocks a locked step.
    pub lock_note: Option<String>,
}

/// Done before `done`, the current one at `done`, the rest locked with what unlocks them.
#[must_use]
pub fn states_of(steps: &[Step], done: usize, started: bool) -> Vec<StepState> {
    steps
        .iter()
        .enumerate()
        .map(|(i, step)| {
            let (status, lock_note) = match i.cmp(&done) {
                std::cmp::Ordering::Less => (StepStatus::Done, None),
                std::cmp::Ordering::Equal if started => (StepStatus::InProgress, None),
                std::cmp::Ordering::Equal => (StepStatus::UpNext, None),
                std::cmp::Ordering::Greater if step.tier == 3 => (
                    StepStatus::Locked,
                    Some("Unlocks after all Tier 2 steps".to_owned()),
                ),
                std::cmp::Ordering::Greater => {
                    let open = step
                        .needs
                        .iter()
                        .filter_map(|n| steps.iter().position(|x| &x.id == n))
                        .find(|j| *j >= done);
                    let after = steps
                        .get(open.unwrap_or(done))
                        .map_or("the step before", |s| s.short.as_str());
                    (StepStatus::Locked, Some(format!("Unlocks after {after}")))
                }
            };
            StepState {
                step: step.clone(),
                status,
                lock_note,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::steps::tests::sample;

    #[test]
    fn states_say_what_unlocks_a_locked_step() {
        let steps = sample();
        let states = states_of(&steps, 1, false);
        let kinds: Vec<_> = states.iter().map(|s| s.status).collect();
        assert_eq!(
            kinds,
            [
                StepStatus::Done,
                StepStatus::UpNext,
                StepStatus::Locked,
                StepStatus::Locked,
                StepStatus::Locked
            ]
        );
        assert_eq!(states[2].lock_note.as_deref(), Some("Unlocks after b"));
        assert_eq!(
            states[3].lock_note.as_deref(),
            Some("Unlocks after all Tier 2 steps")
        );
        assert_eq!(
            states[4].lock_note.as_deref(),
            Some("Unlocks after b"),
            "no open need: the current step"
        );
        assert_eq!(states_of(&steps, 1, true)[1].status, StepStatus::InProgress);
    }
}
