//! The skills the gap offers to add.

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

/// A skill that can be added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GapAddable {
    /// The skill.
    pub skill_id: Uuid,
    /// Its name.
    pub name: String,
}
