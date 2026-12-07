//! DTOs for `/api/v1/users/{user_id}/gap-previews` (route 44).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::api::dto::user_gap_item::UserGapItemCreate;
use crate::domain::user_gap_preview::PathChange;
use crate::domain::validation::FieldErrors;
use crate::services::user_gap_preview::GapChange;

/// The edit to preview.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export)]
pub struct UserGapPreviewCreate {
    /// "add" or "remove".
    pub action: String,
    /// The skill, as an add sends it.
    #[serde(flatten)]
    #[ts(flatten)]
    pub skill: UserGapItemCreate,
}

impl UserGapPreviewCreate {
    /// The change; 422 for an unknown action or skill id.
    pub fn change(&self) -> Result<GapChange, FieldErrors> {
        let add = self.skill.add()?;
        match (self.action.as_str(), add) {
            ("add", add) => Ok(GapChange::Add(add)),
            ("remove", crate::services::user_gap_item::GapAdd::Skill(id)) => {
                Ok(GapChange::Remove(id))
            }
            _ => {
                let mut errors = FieldErrors::default();
                errors.add(
                    "action",
                    "Preview an add or a remove of a skill in your gap.",
                );
                Err(errors)
            }
        }
    }
}

/// What the edit would do (`PathChange` in the client).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserGapPreview {
    /// "Approve path version 3?".
    pub title: String,
    /// What the user did.
    pub reason: String,
    /// "v2 → v3".
    pub version: String,
    /// Finished steps.
    pub kept: Vec<String>,
    /// Steps that join.
    pub added: Vec<String>,
    /// Steps that leave.
    pub removed: Vec<String>,
    /// "+12 h".
    pub hours_delta: Option<String>,
    /// The next step.
    pub next: Option<String>,
    /// "3 steps left · 21 h, about 3 weeks".
    pub ahead: String,
}

impl From<PathChange> for UserGapPreview {
    fn from(c: PathChange) -> Self {
        Self {
            title: c.title,
            reason: c.reason,
            version: c.version,
            kept: c.kept,
            added: c.added,
            removed: c.removed,
            hours_delta: c.hours_delta,
            next: c.next,
            ahead: c.ahead,
        }
    }
}
