//! Typed ids. Graph skills get UUID v5 ids derived from their graph id, so reseeding is
//! idempotent; everything the app creates gets a UUID v7.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The fixed namespace for graph skill ids. Never change it: every stored graph id depends on it.
const SKILL_NAMESPACE: Uuid = Uuid::from_u128(0x6f2a_1c3e_5b7d_4e90_8a1f_2c3d_4e5f_6a7b);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
/// A skill's id: v5 for graph skills, v7 for custom ones.
pub struct SkillId(pub Uuid);

impl SkillId {
    /// The id of a `skills.json` row, from `"skill:<graph_id>"`.
    #[must_use]
    pub fn from_graph_id(graph_id: i32) -> Self {
        Self(Uuid::new_v5(
            &SKILL_NAMESPACE,
            format!("skill:{graph_id}").as_bytes(),
        ))
    }

    /// A new custom skill.
    #[must_use]
    pub fn new_custom() -> Self {
        Self(Uuid::now_v7())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
/// A user's id (v7).
pub struct UserId(pub Uuid);

impl UserId {
    #[must_use]
    /// A new user id.
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }
}

impl Default for UserId {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graph_ids_are_stable_and_distinct() {
        assert_eq!(SkillId::from_graph_id(75), SkillId::from_graph_id(75));
        assert_ne!(SkillId::from_graph_id(75), SkillId::from_graph_id(7));
        assert_eq!(SkillId::from_graph_id(75).0.get_version_num(), 5);
    }

    #[test]
    fn created_ids_are_v7() {
        assert_eq!(SkillId::new_custom().0.get_version_num(), 7);
        assert_eq!(UserId::new().0.get_version_num(), 7);
        assert_eq!(UserId::default().0.get_version_num(), 7);
        assert_ne!(UserId::default(), UserId::default());
    }
}
