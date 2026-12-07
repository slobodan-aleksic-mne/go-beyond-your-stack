//! One skill row on Profile: level, years (derived when a role or project gives them) and the
//! roles and projects it was used in.

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::api::dto::user_skill::LearnedBadge;
use crate::domain::skill_use::{SkillUse as Used, UseKind};
use crate::domain::user_skill::level_word;
use crate::services::user_skill::SkillRow;

/// One skill row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SkillRowView {
    /// The skill.
    pub skill_id: Uuid,
    /// Its name.
    pub name: String,
    /// "profile", or "path" for one only a learning path taught.
    pub source: String,
    /// Years from experience and what the skill carries over to; empty for none.
    pub detail: String,
    /// The roles and projects it is linked to.
    pub used_in: Vec<SkillUse>,
    /// The badge when a learning path taught it.
    pub learned: Option<LearnedBadge>,
    /// Years of experience; null for a skill only a path taught.
    pub years: Option<u8>,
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
    /// A role or a project.
    pub kind: SkillUseKind,
    /// "Backend Engineer · Shopwave".
    pub label: String,
}

impl From<Used> for SkillUse {
    fn from(used: Used) -> Self {
        Self {
            id: used.id,
            kind: match used.kind {
                UseKind::Role => SkillUseKind::Role,
                UseKind::Project => SkillUseKind::Project,
            },
            label: used.label,
        }
    }
}

/// What a skill tag points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum SkillUseKind {
    /// A role.
    Role,
    /// A project.
    Project,
}

impl From<SkillRow> for SkillRowView {
    fn from(row: SkillRow) -> Self {
        let derived = row.usage.years.is_some();
        let years = row.skill.years;
        let unit = if years == 1 { "year" } else { "years" };
        Self {
            skill_id: row.skill.skill_id.0,
            name: row.skill.name,
            source: if row.on_profile { "profile" } else { "path" }.into(),
            detail: if derived {
                format!("{years} {unit}")
            } else {
                String::new()
            },
            used_in: row.usage.uses.into_iter().map(SkillUse::from).collect(),
            learned: row.learned.then(LearnedBadge::skill),
            years: (row.on_profile || derived).then_some(years),
            years_editable: row.on_profile && !derived,
            level: row.skill.level,
            level_word: level_word(row.skill.level).into(),
            removable: row.on_profile,
            remove_warning: row.remove_warning,
        }
    }
}
