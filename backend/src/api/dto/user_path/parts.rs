//! The path's steps and tiers.

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::domain::stack_plan::states::StepStatus;
use crate::domain::user_path::view as path;

/// Where a step is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PathStepStatus {
    /// Finished.
    Done,
    /// Current, started.
    InProgress,
    /// Current, not started.
    UpNext,
    /// Later.
    Locked,
}

impl From<StepStatus> for PathStepStatus {
    fn from(s: StepStatus) -> Self {
        match s {
            StepStatus::Done => Self::Done,
            StepStatus::InProgress => Self::InProgress,
            StepStatus::UpNext => Self::UpNext,
            StepStatus::Locked => Self::Locked,
        }
    }
}

/// One step on Path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PathStep {
    /// The skill.
    pub skill_id: Uuid,
    /// Its name.
    pub name: String,
    /// Where it is.
    pub status: PathStepStatus,
    /// "Up next · 6 h · +60 XP · Lv 1 → 3".
    pub status_line: String,
    /// What unlocks it.
    pub lock_note: Option<String>,
    /// "graph" or "user".
    pub source: String,
    /// XP it gives.
    pub xp: u32,
    /// The current step.
    pub can_mark_done: bool,
    /// Why it sits there; null when done.
    pub reason: Option<String>,
}

/// One tier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PathTier {
    /// "tier1".
    pub id: String,
    /// "Tier 1 · Foundations".
    pub title: String,
    /// "2 steps · 15 h".
    pub meta: String,
    /// Its steps.
    pub steps: Vec<PathStep>,
}

impl From<path::PathTier> for PathTier {
    fn from(t: path::PathTier) -> Self {
        Self {
            id: t.id,
            title: t.title,
            meta: t.meta,
            steps: t
                .steps
                .into_iter()
                .map(|s| PathStep {
                    skill_id: s.skill_id.0,
                    name: s.name,
                    status: s.status.into(),
                    status_line: s.status_line,
                    lock_note: s.lock_note,
                    source: if s.by_user { "user" } else { "graph" }.to_owned(),
                    xp: s.xp,
                    can_mark_done: s.can_mark_done,
                    reason: s.reason,
                })
                .collect(),
        }
    }
}
