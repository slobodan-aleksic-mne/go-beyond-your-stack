//! One version of a goal's path. Version 1 is built from the gap; every gap edit after that
//! saves the next version with what it changed, so Progress can list the diffs. The steps
//! stored with a version are its snapshot; the views follow the plan with the gap's edits.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::skill_completion::GoalFinish;
use crate::domain::{SkillId, UserGoalId, UserPathId};

pub mod change;

pub use change::{first_version, hours_of, next_version, signed_hours, weeks_text};

/// What made a version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PathChangeKind {
    /// Version 1, built from the gap.
    First,
    /// A skill was added to the gap.
    Add,
    /// A skill was removed from the gap.
    Remove,
}

/// What a version meant when it was saved, as Progress lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathDiff {
    /// What made it.
    pub change: PathChangeKind,
    /// The skill added or removed ("`ExUnit`"); the steps for version 1.
    pub names: String,
    /// Study hours it added (negative: removed).
    pub hours: i32,
    /// Finished steps it kept, by short name.
    pub kept: Vec<String>,
    /// "What this meant for you".
    pub lines: Vec<String>,
    /// Where the change was made ("on the gap page").
    pub place: String,
}

/// One step as a version stored it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathStepRow {
    /// The skill.
    pub skill_id: SkillId,
    /// The level it aims for.
    pub target: u8,
    /// 1, 2, or 3 for the capstone.
    pub tier: u8,
    /// Study hours.
    pub hours: u16,
    /// Why it sits there.
    pub why: String,
}

/// A version to save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPath {
    /// Why it was saved ("you changed your gap").
    pub reason: String,
    /// Its steps in order.
    pub steps: Vec<PathStepRow>,
    /// What it meant.
    pub diff: PathDiff,
    /// Set when it leaves nothing to learn: saving it finishes the goal.
    pub finish: Option<GoalFinish>,
}

/// A stored version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserPath {
    /// Its id (the path id the API names).
    pub id: UserPathId,
    /// The goal it belongs to.
    pub goal: UserGoalId,
    /// 1, 2, …
    pub number: u32,
    /// What it meant.
    pub diff: PathDiff,
    /// The user dismissed the "your path changed" banner.
    pub is_change_seen: bool,
    /// When it was saved.
    pub created_at: DateTime<Utc>,
}
