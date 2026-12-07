//! DTOs for `/api/v1/users/{user_id}/skills` (routes 21–24). Every write answers with the whole
//! list: removing a skill can remove the skills built on it.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::domain::{SkillId, UserSkillInput};
use crate::services::user_skill::{NewSkill, UserSkillCreate as Create};

mod list;
mod row;

pub use list::{SkillChoice, UserSkillGroup, UserSkillList, UserSkillQuickAdd};
pub use row::{SkillRowView, SkillUse, SkillUseKind};

/// The green badge on anything a finished learning path gave the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LearnedBadge {
    /// The short text on the badge.
    pub label: String,
    /// Its hover text.
    pub hint: String,
}

impl LearnedBadge {
    /// The badge of a skill whose step is done.
    #[must_use]
    pub fn skill() -> Self {
        Self {
            label: "Learned on path".into(),
            hint: "You finished this skill's step on a learning path".into(),
        }
    }
}

/// `?filter=all|experience|path&sort=recent|years|level` (anything else is the first).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct UserSkillQuery {
    /// Which skills are listed.
    pub filter: Option<String>,
    /// The order inside each group.
    pub sort: Option<String>,
}

/// A picked skill (or a custom name, `skillId` null) with its level and years, and the values
/// for each parent the user lacks.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserSkillCreate {
    /// The skill; `null` for a custom name.
    pub skill_id: Option<Uuid>,
    /// The skill's name (the custom skill's name when `skillId` is null).
    pub name: String,
    /// 1 to 5.
    pub level: u8,
    /// 0 to 60.
    #[serde(deserialize_with = "crate::api::dto::years::required")]
    pub years: u8,
    /// Level and years for the parents added with it.
    #[serde(default)]
    pub parents: Vec<UserSkillCreateParent>,
}

/// A parent's level and years.
#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserSkillCreateParent {
    /// The parent skill.
    pub skill_id: Uuid,
    /// 1 to 5.
    pub level: u8,
    /// 0 to 60.
    #[serde(deserialize_with = "crate::api::dto::years::required")]
    pub years: u8,
}

/// `{ years, level }` from Profile, or `{ level }` from the level dialog.
#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserSkillUpdate {
    /// 1 to 5.
    pub level: u8,
    /// 0 to 60; left as it is when absent.
    #[serde(default, deserialize_with = "crate::api::dto::years::optional")]
    pub years: Option<u8>,
}

impl From<UserSkillCreate> for Create {
    fn from(body: UserSkillCreate) -> Self {
        let parents = body.parents.into_iter().map(|parent| UserSkillInput {
            skill_id: SkillId(parent.skill_id),
            level: parent.level,
            years: parent.years,
        });
        Self {
            skill: body.skill_id.map_or(NewSkill::Custom(body.name), |id| {
                NewSkill::Known(SkillId(id))
            }),
            level: body.level,
            years: body.years,
            parents: parents.collect(),
        }
    }
}
