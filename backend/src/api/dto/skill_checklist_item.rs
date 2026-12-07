//! DTOs for `/api/v1/users/{user_id}/skills/{skill_id}/checklist-items` (routes 56–57).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::domain::skill_checklist_item::Checklist;

/// The step's checklist (`Checklist` in the client).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SkillChecklistItemList {
    /// One flag per item.
    pub checked: Vec<bool>,
    /// "2 / 3".
    pub count_text: String,
    /// Every item is ticked.
    pub can_mark_done: bool,
}

impl From<Checklist> for SkillChecklistItemList {
    fn from(c: Checklist) -> Self {
        Self {
            checked: c.checked,
            count_text: c.count_text,
            can_mark_done: c.can_mark_done,
        }
    }
}

/// Ticks or unticks one item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SkillChecklistItemUpdate {
    /// Ticked.
    pub is_done: bool,
}

/// The item after the update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SkillChecklistItem {
    /// Its index.
    pub id: String,
    /// Ticked.
    pub is_done: bool,
}
