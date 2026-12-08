//! Each step's state: done before the steps done, the current one up next or in progress, the
//! rest locked with what unlocks them.

use super::steps::Step;
use super::trail::Trail;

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

impl StepState {
    /// Locked only because its turn has not come: everything it needs is done.
    #[must_use]
    pub fn is_waiting(&self) -> bool {
        (self.lock_note.as_deref()).is_some_and(|note| note.starts_with("Waiting"))
    }
}

/// The step finished last; `None` before the first.
#[must_use]
pub fn last_done(states: &[StepState]) -> Option<&StepState> {
    states.iter().rfind(|s| s.status == StepStatus::Done)
}

/// The finished steps done, the current one up next (in progress when `started`), the rest
/// locked with what unlocks them.
#[must_use]
pub fn states_of(trail: &Trail, started: bool) -> Vec<StepState> {
    let (steps, done) = (trail.all(), trail.done());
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
                    let note = match open.and_then(|j| steps.get(j)) {
                        Some(need) => format!("Unlocks after {}", need.short),
                        // Nothing it needs is open: only its turn has not come.
                        None => format!("Waiting · step {}", i + 1),
                    };
                    (StepStatus::Locked, Some(note))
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
        let trail = Trail::new(sample(), 1);
        let states = states_of(&trail, false);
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
            Some("Waiting · step 4"),
            "no open need: only its turn"
        );
        assert_eq!(
            states[4].lock_note.as_deref(),
            Some("Unlocks after all Tier 2 steps")
        );
        assert_eq!(states_of(&trail, true)[1].status, StepStatus::InProgress);
    }
}
