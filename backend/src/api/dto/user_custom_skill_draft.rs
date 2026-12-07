//! DTOs for `POST /api/v1/users/{user_id}/custom-skill-drafts` (route 26): a name and a note in,
//! the AI's draft (or the labelled template) out.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::domain::user_custom_skill_draft::{
    CustomDraft, DraftPrerequisite as Prerequisite, DraftSource as Source, PLACEMENT,
};

/// The skill to draft.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct UserCustomSkillDraftCreate {
    /// The skill's name, 1–80 characters.
    #[serde(default)]
    pub name: String,
    /// What the user needs it for; at most 2,000 characters.
    #[serde(default)]
    pub note: String,
}

/// Who wrote a draft.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum DraftSource {
    /// The AI.
    Ai,
    /// The template, because the AI was off or failed.
    Fallback,
    /// The user's own words.
    User,
}

/// Where the skill goes in the plan, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DraftPlacement {
    /// "Tier 2 · Core".
    pub label: String,
    /// Why it goes there.
    pub reason: String,
}

/// A graph skill to learn first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DraftPrerequisite {
    /// The graph skill.
    pub skill_id: Uuid,
    /// Its name.
    pub name: String,
    /// Why it comes first.
    pub reason: String,
}

/// A custom skill's draft; nothing counts toward the gap until the user adds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserCustomSkillDraft {
    /// Sent back when the skill is added.
    pub draft_id: Uuid,
    /// The skill's name.
    pub name: String,
    /// Who wrote it.
    pub source: DraftSource,
    /// Set when the draft comes from the template.
    pub notice: Option<String>,
    /// What the skill is.
    pub description: String,
    /// Where it goes.
    pub placement: DraftPlacement,
    /// What to learn first.
    pub prerequisites: Vec<DraftPrerequisite>,
    /// Study hours.
    pub hours: u8,
    /// "About 5 hours · target level 3".
    pub effort_text: String,
    /// How it relates to what the user knows.
    pub transfer_note: String,
    /// 2–5 checks; they become the step's exercise.
    pub checklist: Vec<String>,
}

impl From<Source> for DraftSource {
    fn from(source: Source) -> Self {
        match source {
            Source::Ai => Self::Ai,
            Source::Fallback => Self::Fallback,
            Source::User => Self::User,
        }
    }
}

impl From<Prerequisite> for DraftPrerequisite {
    fn from(p: Prerequisite) -> Self {
        Self {
            skill_id: p.skill_id.0,
            name: p.name,
            reason: p.reason,
        }
    }
}

impl From<CustomDraft> for UserCustomSkillDraft {
    fn from(draft: CustomDraft) -> Self {
        let placement = DraftPlacement {
            label: PLACEMENT.into(),
            reason: draft.placement_reason(),
        };
        let (notice, effort_text) = (draft.notice().map(Into::into), draft.effort_text());
        let d = draft.details;
        Self {
            draft_id: draft.id.0,
            name: draft.name,
            source: draft.source.into(),
            notice,
            description: d.description,
            placement,
            prerequisites: d.prerequisites.into_iter().map(Into::into).collect(),
            hours: d.hours,
            effort_text,
            transfer_note: d.transfer_note,
            checklist: d.checklist,
        }
    }
}
