//! DTOs for `/api/v1/home-stacks` (routes 3 and 4).

use serde::Serialize;
use ts_rs::TS;

use crate::api::paging::Page;
use crate::domain::stack_catalog::{self as home, StackChoice};

/// One row of a stack dropdown (home or goal stack), with what it is and its skills.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct StackOption {
    /// What is sent back.
    pub value: String,
    /// "Python / Django".
    pub label: String,
    /// What it is.
    pub description: String,
    /// The line under it.
    pub detail: String,
    /// The short text on the right.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub hint: Option<String>,
    /// 0 for a language, 1 for a framework under it.
    pub depth: u32,
}

impl From<StackChoice> for StackOption {
    fn from(c: StackChoice) -> Self {
        Self {
            value: c.value,
            label: c.label,
            description: c.description,
            detail: c.detail,
            hint: c.hint,
            depth: u32::try_from(c.depth).unwrap_or(u32::MAX),
        }
    }
}

/// A page of home stacks.
pub type HomeStackPage = Page<StackOption>;

/// One skill of the home stack, with the years and level it starts at.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HomeStackSkill {
    /// The skill.
    pub skill_id: String,
    /// "Python".
    pub name: String,
    /// One year to start with.
    pub years: f32,
    /// Level 3 to start with.
    pub level: u8,
}

/// The chosen home stack's card (`HomeStackCard` in the client).
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct HomeStack {
    /// "Python / Django".
    pub label: String,
    /// "Language" or "Framework on Python".
    pub kind: String,
    /// What it means for the goals.
    pub description: String,
    /// "Close: … · Medium: … · Far: …".
    pub summary: String,
    /// Its skills, language first.
    pub skills: Vec<HomeStackSkill>,
}

impl From<home::HomeStackCard> for HomeStack {
    fn from(card: home::HomeStackCard) -> Self {
        Self {
            label: card.label,
            kind: card.kind,
            description: card.description,
            summary: card.summary,
            skills: card
                .skills
                .into_iter()
                .map(|(id, name)| HomeStackSkill {
                    skill_id: id.0.to_string(),
                    name,
                    years: 1.0,
                    level: 3,
                })
                .collect(),
        }
    }
}
