//! The skills panel as Profile shows it: groups of rows, the sort choices, level words and
//! quick-add.

use serde::Serialize;
use ts_rs::TS;

use crate::api::dto::skill::SkillOption;
use crate::domain::user_skill::level_word;
use crate::domain::{SkillFilter, SkillSort};
use crate::services::user_skill::{SkillGroup, UserSkillView};

use super::row::SkillRowView;

/// The whole panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserSkillList {
    /// The filters the menu offers.
    pub filters: Vec<SkillChoice>,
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

/// Quick-add's label and skills.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct UserSkillQuickAdd {
    /// "Common for Django developers".
    pub label: String,
    /// Up to four skills, each with its missing parents.
    pub skills: Vec<SkillOption>,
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
        let choice = |id: &str, label: &str| SkillChoice {
            id: id.into(),
            label: label.into(),
        };
        Self {
            filters: (SkillFilter::ALL.iter())
                .map(|(_, id, label)| choice(id, label))
                .collect(),
            sorts: (SkillSort::ALL.iter())
                .map(|(_, id, label)| choice(id, label))
                .collect(),
            groups: view.groups.into_iter().map(Into::into).collect(),
            level_words: (1..=5).map(|level| level_word(level).to_owned()).collect(),
            quick_add: UserSkillQuickAdd {
                label: view.quick_add_label,
                skills: view.quick_add.into_iter().map(Into::into).collect(),
            },
        }
    }
}
