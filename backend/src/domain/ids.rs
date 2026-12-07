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

/// Declares an id for rows the app creates: a UUID v7, so ids sort by creation time.
macro_rules! app_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub Uuid);

        impl $name {
            /// A new id.
            #[must_use]
            pub fn new() -> Self {
                Self(Uuid::now_v7())
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}

app_id!(
    /// A user's id.
    UserId
);
app_id!(
    /// A role on a user's Experience.
    UserRoleId
);
app_id!(
    /// A project on a user's Experience.
    UserProjectId
);

app_id!(
    /// A user's goal.
    UserGoalId
);
app_id!(
    /// One version of a goal's path.
    UserPathId
);
app_id!(
    /// A stored level quiz.
    SkillQuizId
);
app_id!(
    /// A custom skill's draft (AI, fallback or the user's own words).
    UserCustomSkillDraftId
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graph_ids_are_stable_and_distinct() {
        assert_eq!(SkillId::from_graph_id(75), SkillId::from_graph_id(75));
        assert_ne!(SkillId::from_graph_id(75), SkillId::from_graph_id(7));
        assert_eq!(SkillId::from_graph_id(75).0.get_version_num(), 5);
        assert_eq!(UserRoleId::default().0.get_version_num(), 7);
        assert_ne!(UserProjectId::default(), UserProjectId::new());
        assert_ne!(SkillQuizId::default(), SkillQuizId::new());
        assert_ne!(
            UserCustomSkillDraftId::default(),
            UserCustomSkillDraftId::new()
        );
    }

    #[test]
    fn created_ids_are_v7() {
        assert_eq!(SkillId::new_custom().0.get_version_num(), 7);
        assert_eq!(UserId::new().0.get_version_num(), 7);
        assert_eq!(UserId::default().0.get_version_num(), 7);
        assert_ne!(UserId::default(), UserId::default());
    }
}
