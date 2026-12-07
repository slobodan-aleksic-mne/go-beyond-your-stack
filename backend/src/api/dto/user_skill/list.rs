//! The skills panel as Profile shows it: groups of rows, the sort choices, level words and
//! quick-add.

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::api::dto::skill::SkillOption;
use crate::domain::SkillSort;
use crate::domain::user_skill::level_word;
use crate::services::user_skill::{SkillGroup, SkillRow, UserSkillView};

/// The whole panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserSkillList {
    /// The orders the sort menu offers.
    pub sorts: Vec<SkillChoice>,
    /// Non-empty groups in display order.
    pub groups: Vec<UserSkillGroup>,
    /// Words for levels 1–5.
    pub level_words: Vec<String>,
    /// "Common for Django developers" and its skills.
    pub quick_add: UserSkillQuickAdd,
}

/// A choice in a menu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SkillChoice {
    /// "recent".
    pub id: String,
    /// "Most recent".
    pub label: String,
}

/// One group ("Languages · 2 skills").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct UserSkillGroup {
    /// "languages".
    pub id: String,
    /// "Languages".
    pub title: String,
    /// "2 skills".
    pub meta: String,
    /// The rows.
    pub skills: Vec<SkillRowView>,
}

/// One skill row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SkillRowView {
    /// The skill.
    pub skill_id: Uuid,
    /// Its name.
    pub name: String,
    /// "profile".
    pub source: String,
    /// Years from experience and what the skill carries over to; empty for none.
    pub detail: String,
    /// The roles and projects it is linked to.
    pub used_in: Vec<SkillUse>,
    /// Years of experience.
    pub years: u8,
    /// The user types the years (no role or project gives them).
    pub years_editable: bool,
    /// 1 to 5.
    pub level: u8,
    /// "Strong".
    pub level_word: String,
    /// Profile skills can be removed.
    pub removable: bool,
    /// Set when other skills build on it: removing it removes them too.
    pub remove_warning: Option<String>,
}

/// A role or project a skill was used in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SkillUse {
    /// The role's or project's id.
    pub id: Uuid,
    /// "role" or "project".
    pub kind: String,
    /// "Backend Engineer · Shopwave".
    pub label: String,
}

/// Quick-add's label and skills.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct UserSkillQuickAdd {
    /// "Common for Django developers".
    pub label: String,
    /// Up to four skills, each with its missing parents.
    pub skills: Vec<SkillOption>,
}

impl From<SkillRow> for SkillRowView {
    fn from(row: SkillRow) -> Self {
        Self {
            skill_id: row.skill.skill_id.0,
            name: row.skill.name,
            source: "profile".into(),
            detail: String::new(),
            used_in: Vec::new(),
            years: row.skill.years,
            years_editable: true,
            level: row.skill.level,
            level_word: level_word(row.skill.level).into(),
            removable: true,
            remove_warning: row.remove_warning,
        }
    }
}

impl From<SkillGroup> for UserSkillGroup {
    fn from(group: SkillGroup) -> Self {
        let count = group.rows.len();
        let unit = if count == 1 { "skill" } else { "skills" };
        Self {
            id: group.id.into(),
            title: group.title.into(),
            meta: format!("{count} {unit}"),
            skills: group.rows.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<UserSkillView> for UserSkillList {
    fn from(view: UserSkillView) -> Self {
        let sorts = SkillSort::ALL.iter().map(|(_, id, label)| SkillChoice {
            id: (*id).into(),
            label: (*label).into(),
        });
        Self {
            sorts: sorts.collect(),
            groups: view.groups.into_iter().map(Into::into).collect(),
            level_words: (1..=5).map(|level| level_word(level).to_owned()).collect(),
            quick_add: UserSkillQuickAdd {
                label: view.quick_add_label,
                skills: view.quick_add.into_iter().map(Into::into).collect(),
            },
        }
    }
}
