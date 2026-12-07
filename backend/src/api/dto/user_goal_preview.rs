//! DTOs for `/api/v1/users/{user_id}/goal-previews` (route 39). The request is the goal picked,
//! as route 37 takes it (`UserGoalCreate`).

use serde::Serialize;
use ts_rs::TS;

use crate::api::dto::user_gap_preview::UserGapPreview;
use crate::domain::user_goal_preview::{GoalPreview, RowKind};

/// What a preview line says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum GoalPreviewRowKind {
    /// Finished work that stays.
    Kept,
    /// What starts.
    Add,
    /// What is put aside.
    Remove,
    /// Where the current path goes.
    History,
}

/// One preview line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct GoalPreviewRow {
    /// What it says.
    pub kind: GoalPreviewRowKind,
    /// The line.
    pub text: String,
}

/// The dry run of a switch (`GoalPreview` in the client).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserGoalPreview {
    /// The goal is the current one.
    pub is_current: bool,
    /// "starts a new path".
    pub version_text: String,
    /// The lines.
    pub rows: Vec<GoalPreviewRow>,
    /// The same as chips; null for the current goal.
    pub change: Option<UserGapPreview>,
}

impl From<GoalPreview> for UserGoalPreview {
    fn from(p: GoalPreview) -> Self {
        Self {
            is_current: p.is_current,
            version_text: p.version_text,
            rows: (p.rows.into_iter())
                .map(|(kind, text)| GoalPreviewRow {
                    kind: match kind {
                        RowKind::Kept => GoalPreviewRowKind::Kept,
                        RowKind::Add => GoalPreviewRowKind::Add,
                        RowKind::Remove => GoalPreviewRowKind::Remove,
                        RowKind::History => GoalPreviewRowKind::History,
                    },
                    text,
                })
                .collect(),
            change: p.change.map(UserGapPreview::from),
        }
    }
}
