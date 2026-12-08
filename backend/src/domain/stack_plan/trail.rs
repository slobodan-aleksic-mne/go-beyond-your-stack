//! `Trail`: a path's steps with the finished ones first. It is cut in one place only, so no caller
//! can cut past the end.

use std::collections::HashMap;
use std::hash::BuildHasher;

use super::steps::Step;
use crate::domain::SkillId;

/// A path's steps and how many leading ones are finished (never more than there are).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trail {
    steps: Vec<Step>,
    done: usize,
}

impl Trail {
    /// `steps` with the first `done` finished; all of them for a `done` past the end.
    #[must_use]
    pub fn new(steps: Vec<Step>, done: usize) -> Self {
        let done = done.min(steps.len());
        Self { steps, done }
    }

    /// `steps` after the levels `reached`: finished are the leading steps whose skill reached
    /// the step's target.
    #[must_use]
    pub fn reached<S: BuildHasher>(steps: Vec<Step>, reached: &HashMap<SkillId, u8, S>) -> Self {
        let done = (steps.iter())
            .take_while(|s| reached.get(&s.skill_id).is_some_and(|l| *l >= s.target))
            .count();
        Self { steps, done }
    }

    /// Every step.
    #[must_use]
    pub fn all(&self) -> &[Step] {
        &self.steps
    }

    /// The finished steps.
    #[must_use]
    pub fn finished(&self) -> &[Step] {
        self.steps.get(..self.done).unwrap_or_default()
    }

    /// The steps still to do, the current one first.
    #[must_use]
    pub fn ahead(&self) -> &[Step] {
        self.steps.get(self.done..).unwrap_or_default()
    }

    /// The step to do now; `None` once every step is finished.
    #[must_use]
    pub fn current(&self) -> Option<&Step> {
        self.ahead().first()
    }

    /// How many steps are finished.
    #[must_use]
    pub fn done(&self) -> usize {
        self.done
    }

    /// Every step is finished.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.ahead().is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::steps::tests::sample;

    #[test]
    fn it_is_cut_between_the_finished_steps_and_the_ones_ahead() {
        let steps = sample();
        let trail = Trail::new(steps.clone(), 2);
        assert_eq!(trail.finished(), &steps[..2]);
        assert_eq!(
            (trail.ahead(), trail.current()),
            (&steps[2..], steps.get(2))
        );
        assert!(!trail.is_complete());
    }

    #[test]
    fn it_never_counts_past_the_end() {
        let trail = Trail::new(sample(), 99);
        assert_eq!((trail.done(), trail.finished().len()), (5, 5));
        assert_eq!((trail.current(), trail.is_complete()), (None, true));
    }

    #[test]
    fn steps_are_done_while_the_level_reached_meets_their_target() {
        let steps = sample();
        let reached = HashMap::from([
            (steps[0].skill_id, 3),
            (steps[1].skill_id, 2),
            (steps[2].skill_id, 5),
        ]);
        let trail = Trail::reached(steps.clone(), &reached);
        assert_eq!(trail.done(), 1, "b is below its target, so c waits");
        assert_eq!(Trail::reached(steps, &HashMap::new()).done(), 0);
    }
}
