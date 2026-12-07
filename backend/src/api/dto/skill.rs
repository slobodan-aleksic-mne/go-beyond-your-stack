//! DTOs for `GET /api/v1/skills` (route 2), and the skill option every skill dropdown shows.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::api::paging::Page;
use crate::domain::graph::quick_add::QuickAddSkill;
use crate::domain::graph::{SkillOption as Option_, SkillRef};

/// `?exclude=<id,id>&custom=false`, next to the paging parameters (`PageQuery`, read on its own: serde's
/// `flatten` would read every number in a query string as text).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SkillQuery {
    /// Ids the caller already picked, comma-separated.
    pub exclude: Option<String>,
    /// `false` leaves out "add as custom": the wizard has no user to store one for.
    pub custom: Option<bool>,
}

/// One dropdown row: a stored skill, or "add as custom" (`skillId` null).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SkillOption {
    /// The skill; `null` for a custom name not stored yet.
    pub skill_id: Option<Uuid>,
    /// Its name.
    pub name: String,
    /// Its Profile category ("Framework").
    pub category: String,
    /// "Add as custom".
    pub custom: bool,
    /// Ancestors the user lacks, outermost first: added with it.
    pub parents: Vec<SkillOptionParent>,
    /// "JavaScript / TypeScript / Angular".
    pub chain: String,
    /// Why it is listed but cannot be picked ("You have it").
    pub unavailable: Option<String>,
}

/// A parent added with the picked skill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SkillOptionParent {
    /// The skill.
    pub skill_id: Uuid,
    /// Its name.
    pub name: String,
    /// Its Profile category.
    pub category: String,
}

/// A page of skill options.
pub type SkillPage = Page<SkillOption>;

impl SkillQuery {
    /// The excluded ids; malformed ones are ignored (they match no skill anyway).
    #[must_use]
    pub fn excluded(&self) -> std::collections::HashSet<crate::domain::SkillId> {
        let ids = self.exclude.as_deref().unwrap_or_default().split(',');
        ids.filter_map(|id| id.trim().parse().ok())
            .map(crate::domain::SkillId)
            .collect()
    }
}

impl From<SkillRef> for SkillOptionParent {
    fn from(skill: SkillRef) -> Self {
        Self {
            skill_id: skill.id.0,
            name: skill.name,
            category: skill.category.as_str().to_owned(),
        }
    }
}

impl From<Option_> for SkillOption {
    fn from(option: Option_) -> Self {
        Self {
            skill_id: option.id.map(|id| id.0),
            name: option.name,
            category: option.category.as_str().to_owned(),
            custom: option.is_new,
            parents: option.parents.into_iter().map(Into::into).collect(),
            chain: option.chain,
            unavailable: option.unavailable,
        }
    }
}

impl From<QuickAddSkill> for SkillOption {
    fn from(add: QuickAddSkill) -> Self {
        Self {
            skill_id: Some(add.skill.id.0),
            chain: add.skill.name.clone(),
            name: add.skill.name,
            category: add.skill.category.as_str().into(),
            custom: false,
            parents: add
                .parents
                .into_iter()
                .map(SkillOptionParent::from)
                .collect(),
            unavailable: None,
        }
    }
}
