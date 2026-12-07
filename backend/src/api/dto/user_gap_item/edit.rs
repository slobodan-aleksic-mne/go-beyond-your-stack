//! The gap edits' bodies: adding a skill, a review decision, and what an edit did.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::domain::user_custom_skill_draft::CustomInput;
use crate::domain::validation::FieldErrors;
use crate::domain::{SkillId, UserCustomSkillDraftId};
use crate::services::user_gap_item::{CustomAdd, GapAdd};

/// A skill to add (`GapSkillAdd` in the client): a graph skill by id, or a custom one by name.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserGapItemCreate {
    /// The skill; empty or missing for a new custom skill.
    #[serde(default)]
    pub skill_id: Option<String>,
    /// Its name.
    #[serde(default)]
    pub name: String,
    /// A custom skill the user typed.
    #[serde(default)]
    pub custom: Option<bool>,
    /// The custom skill's draft (route 26) it is added with.
    #[serde(default)]
    pub draft_id: Option<String>,
    /// The custom skill's description, as kept or written.
    #[serde(default)]
    pub description: Option<String>,
    /// The custom skill's 2–5 checks, as kept or written.
    #[serde(default)]
    pub checklist: Option<Vec<String>>,
    /// The path version the client looked at (409 when another was saved since).
    #[serde(default)]
    pub expected_version: Option<u32>,
}

impl UserGapItemCreate {
    /// The skill to add; 422 for an id that is no UUID.
    pub fn add(&self) -> Result<GapAdd, FieldErrors> {
        match self
            .skill_id
            .as_deref()
            .filter(|id| !id.is_empty() && self.custom != Some(true))
        {
            None => Ok(GapAdd::Custom(self.name.clone(), self.custom_add()?)),
            Some(id) => id
                .parse::<Uuid>()
                .map(|id| GapAdd::Skill(SkillId(id)))
                .map_err(|_| {
                    let mut errors = FieldErrors::default();
                    errors.add("skillId", "Pick a skill from the list.");
                    errors
                }),
        }
    }
}

impl UserGapItemCreate {
    /// The custom part: the draft (422 for an id that is no UUID) and the user's words.
    fn custom_add(&self) -> Result<CustomAdd, FieldErrors> {
        let draft = match self.draft_id.as_deref().filter(|id| !id.is_empty()) {
            None => None,
            Some(id) => Some(
                id.parse::<Uuid>()
                    .map(UserCustomSkillDraftId)
                    .map_err(|_| {
                        let mut errors = FieldErrors::default();
                        errors.add("draftId", "Not a valid draft id.");
                        errors
                    })?,
            ),
        };
        let words = self.description.is_some() || self.checklist.is_some();
        let input = words.then(|| CustomInput {
            description: self.description.clone().unwrap_or_default(),
            checklist: self.checklist.clone().unwrap_or_default(),
        });
        Ok(CustomAdd { draft, input })
    }
}

/// A review decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum GapItemStatus {
    /// Counts toward the gap.
    Approved,
    /// Left out.
    Rejected,
    /// Waits for review.
    Suggested,
}

/// A review decision (`{ status }`); only a project goal has suggestions to review.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserGapItemUpdate {
    /// The decision.
    pub status: GapItemStatus,
    /// The path version the client looked at.
    #[serde(default)]
    pub expected_version: Option<u32>,
}

/// `DELETE …/gap-items/{item_id}?expectedVersion=`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserGapItemDelete {
    /// The path version the client looked at.
    #[serde(default)]
    pub expected_version: Option<u32>,
}

/// What an edit did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct UserGapItemSaved {
    /// "Ecto removed from your gap · saved as path version 3; …".
    pub message: String,
}
