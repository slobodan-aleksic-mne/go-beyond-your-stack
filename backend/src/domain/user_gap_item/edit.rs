//! What a gap edit may do: finished work stays, the gap keeps one skill, a finished path only
//! grows when a skill is learned for a role or project, and a skill is in the gap once.

use crate::domain::SkillId;
use crate::domain::stack_plan::fit::Have;
use crate::domain::stack_plan::steps::Step;

/// Why an edit is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GapEditError {
    /// The skill is no step of this gap (404).
    #[error("This skill is not in your gap.")]
    NotInGap,
    /// The step is finished (409).
    #[error("You finished {0}: finished work stays on your path.")]
    Finished(String),
    /// It is the last skill (422).
    #[error("Keep at least one skill in your gap.")]
    LastSkill,
    /// Every step is done (422).
    #[error("Your path is complete, so its gap no longer changes.")]
    Complete,
    /// The skill is a step already (409).
    #[error("{0} is already in your gap.")]
    AlreadyIn(String),
    /// The user has the skill already (409): never learn twice.
    #[error("You already know {0}.")]
    AlreadyKnown(String),
    /// The client saw another path version (409).
    #[error("Your path changed meanwhile; reload it and try again.")]
    Stale,
}

/// The gap's steps and how far the path got.
#[derive(Debug, Clone, Copy)]
pub struct GapState<'a> {
    /// The steps, capstone included.
    pub steps: &'a [Step],
    /// Leading steps done.
    pub done: usize,
    /// The path is built.
    pub built: bool,
    /// What the user knows (profile and other finished paths).
    pub have: &'a Have,
    /// The latest version.
    pub version: u32,
}

impl GapState<'_> {
    /// Refused when the client saw a version other than the latest.
    pub fn seen(&self, expected: Option<u32>) -> Result<(), GapEditError> {
        match expected {
            Some(v) if v != self.version => Err(GapEditError::Stale),
            _ => Ok(()),
        }
    }

    /// Every step is done.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.built && self.done >= self.steps.len()
    }

    /// The name of the step `skill` removes; refused for a finished step, the last skill or a
    /// complete path.
    pub fn remove(&self, skill: SkillId) -> Result<String, GapEditError> {
        let at = self
            .steps
            .iter()
            .position(|s| s.skill_id == skill && s.skill.is_some())
            .ok_or(GapEditError::NotInGap)?;
        let step = &self.steps[at];
        if self.is_complete() {
            return Err(GapEditError::Complete);
        }
        if self.built && at < self.done {
            return Err(GapEditError::Finished(step.short.clone()));
        }
        if self.steps.iter().filter(|s| s.skill.is_some()).count() <= 1 {
            return Err(GapEditError::LastSkill);
        }
        Ok(step.name.clone())
    }

    /// Whether adding `skill` (named `name`) goes after the capstone; refused when it is a step
    /// already, or on a complete path unless it is learned for a role or project (`extend`).
    pub fn add(&self, skill: SkillId, name: &str, extend: bool) -> Result<bool, GapEditError> {
        if self.steps.iter().any(|s| s.skill_id == skill) {
            return Err(GapEditError::AlreadyIn(name.to_owned()));
        }
        if self.have.contains(&skill) {
            return Err(GapEditError::AlreadyKnown(name.to_owned()));
        }
        let complete = self.is_complete();
        if complete && !extend {
            return Err(GapEditError::Complete);
        }
        Ok(complete)
    }
}
