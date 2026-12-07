//! "When the path changes": every version and what it meant for the user.

use serde::Serialize;
use ts_rs::TS;

use crate::domain::path_progress_report::{DiffRow as Row, VersionDiff as Diff};

/// One row of a diff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DiffRow {
    /// "add", "remove" or "done".
    pub kind: String,
    /// The steps it names.
    pub names: String,
    /// Why.
    pub reason: String,
    /// "+6 h"; null for finished work.
    pub hours: Option<String>,
}

/// What a version meant for the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DiffImpact {
    /// "What this meant for you".
    pub title: String,
    /// The lines.
    pub lines: Vec<String>,
}

/// One version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct VersionDiff {
    /// "v1-v2".
    pub id: String,
    /// "v1 → v2".
    pub tab: String,
    /// "Version 1 → 2".
    pub title: String,
    /// When and why.
    pub meta: String,
    /// What it meant.
    pub impact: DiffImpact,
    /// The rows.
    pub rows: Vec<DiffRow>,
}

impl From<Diff> for VersionDiff {
    fn from(d: Diff) -> Self {
        Self {
            id: d.id,
            tab: d.tab,
            title: d.title,
            meta: d.meta,
            impact: DiffImpact {
                title: "What this meant for you".into(),
                lines: d.lines,
            },
            rows: (d.rows.into_iter())
                .map(|r: Row| DiffRow {
                    kind: r.kind.into(),
                    names: r.names,
                    reason: r.reason,
                    hours: r.hours,
                })
                .collect(),
        }
    }
}

/// Every version, and the one shown first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PathChanges {
    /// The latest version's number.
    pub current_version: u32,
    /// Oldest first.
    pub diffs: Vec<VersionDiff>,
    /// The change that led to the current version.
    pub open_diff_id: String,
}

impl PathChanges {
    /// The versions, the latest open.
    #[must_use]
    pub fn of(current_version: u32, diffs: Vec<Diff>) -> Self {
        let diffs: Vec<VersionDiff> = diffs.into_iter().map(VersionDiff::from).collect();
        Self {
            current_version,
            open_diff_id: diffs.last().map(|d| d.id.clone()).unwrap_or_default(),
            diffs,
        }
    }
}
