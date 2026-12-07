//! A skill linked to a role or project as Experience shows it, and one being learned for it.

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::api::dto::user_skill::LearnedBadge;
use crate::domain::LinkedSkill as Linked;

/// A skill linked to a role or project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LinkedSkill {
    /// The skill.
    pub skill_id: Uuid,
    /// Its name.
    pub name: String,
    /// On the profile: styles the chip.
    pub on_profile: bool,
    /// How far it nests under its linked parents (Django under Python is 1).
    pub depth: u8,
    /// The profile's level; `null` when not on the profile.
    pub level: Option<u8>,
    /// The badge when a learning path taught it.
    pub learned: Option<LearnedBadge>,
}

/// A skill being learned for a role or project on the path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LearningSkill {
    /// The skill.
    pub skill_id: Uuid,
    /// Its name.
    pub name: String,
    /// Where it is on the path.
    pub hint: String,
}

impl From<Linked> for LinkedSkill {
    fn from(skill: Linked) -> Self {
        Self {
            skill_id: skill.skill_id.0,
            name: skill.name,
            on_profile: skill.level.is_some(),
            depth: skill.depth,
            level: skill.level,
            learned: skill.learned.then(LearnedBadge::skill),
        }
    }
}

/// The links as sent to the client.
pub fn links(skills: Vec<Linked>) -> Vec<LinkedSkill> {
    skills.into_iter().map(LinkedSkill::from).collect()
}
