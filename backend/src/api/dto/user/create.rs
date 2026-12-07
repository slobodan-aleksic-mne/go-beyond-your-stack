//! The request of route 13: the onboarding draft, sent once to create the profile.

use serde::Deserialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::api::dto::user_goal::UserGoalCreate;
use crate::domain::onboarding_check::Draft;
use crate::domain::{SkillId, UserSkillInput};

/// The onboarding draft, sent once to create the profile.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserCreate {
    /// The user's name.
    pub name: String,
    /// The home stack chain; empty for a newcomer.
    #[serde(default)]
    pub home_stack: String,
    /// The skills the user has.
    #[serde(default)]
    pub skills: Vec<UserCreateSkill>,
    /// The first goal; `null` saves the profile without one.
    #[serde(default)]
    pub goal: Option<UserGoalCreate>,
}

/// One skill in the draft.
#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserCreateSkill {
    /// The skill.
    pub skill_id: Uuid,
    /// Years of experience.
    #[serde(deserialize_with = "crate::api::dto::years::required")]
    pub years: u8,
    /// 1 to 5.
    pub level: u8,
}

impl From<UserCreate> for Draft {
    fn from(body: UserCreate) -> Self {
        let skills = body.skills.into_iter().map(|skill| UserSkillInput {
            skill_id: SkillId(skill.skill_id),
            level: skill.level,
            years: skill.years,
        });
        Self {
            name: body.name,
            home_stack: body.home_stack,
            skills: skills.collect(),
            goal: body.goal.map(Into::into),
        }
    }
}
