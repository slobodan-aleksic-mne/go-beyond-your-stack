//! DTOs for `/api/v1/users/{user_id}/skills/{skill_id}/completions` (route 58).

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

/// The step marked done.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SkillCompletion {
    /// Its skill.
    pub skill_id: Uuid,
}
