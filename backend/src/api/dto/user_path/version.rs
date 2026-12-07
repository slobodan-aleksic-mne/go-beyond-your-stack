//! The path versions list and the change-seen update.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

/// One version in the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserPathItem {
    /// The version.
    pub id: Uuid,
    /// Its number.
    pub version_number: u32,
    /// The latest one.
    pub is_active: bool,
}

/// The current goal's versions, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct UserPathList {
    /// The versions.
    pub items: Vec<UserPathItem>,
}

/// Marks the version's change as seen.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserPathUpdate {
    /// Always true.
    pub is_change_seen: bool,
}

/// The version after the update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserPathSeen {
    /// The version.
    pub id: Uuid,
    /// True.
    pub is_change_seen: bool,
}
