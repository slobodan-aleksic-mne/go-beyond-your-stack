//! DTOs for `/api/v1/stack-suggestions` (route 8): a project description in, up to three goal
//! stacks with a reason each and every other goal stack out.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::api::dto::user_goal::Distance;
use crate::domain::stack_suggestion as domain;
use crate::domain::{FieldErrors, UserId};

/// `POST /api/v1/stack-suggestions`.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StackSuggestionCreate {
    /// The project, 1–2,000 characters.
    pub description: String,
    /// The home stack the distances are measured from; none or empty: no distances.
    #[serde(default)]
    #[ts(optional)]
    pub home_stack: Option<String>,
    /// The user asking, once they exist: their AI assistance switch is honoured.
    #[serde(default)]
    #[ts(optional)]
    pub user_id: Option<String>,
}

impl StackSuggestionCreate {
    /// The user asking; 422 on "userId" for an id that is no UUID.
    pub fn user(&self) -> Result<Option<UserId>, FieldErrors> {
        let Some(id) = self.user_id.as_deref().filter(|id| !id.is_empty()) else {
            return Ok(None);
        };
        id.parse::<Uuid>().map(|id| Some(UserId(id))).map_err(|_| {
            let mut errors = FieldErrors::default();
            errors.add("userId", "Not a valid user id.");
            errors
        })
    }
}

/// Who picked the stacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum SuggestionSource {
    /// The AI.
    Ai,
    /// The keyword match.
    Fallback,
}

impl From<domain::SuggestionSource> for SuggestionSource {
    fn from(source: domain::SuggestionSource) -> Self {
        match source {
            domain::SuggestionSource::Ai => Self::Ai,
            domain::SuggestionSource::Fallback => Self::Fallback,
        }
    }
}

/// One suggested stack (`StackSuggestion` in the client).
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StackSuggestion {
    /// The goal stack's key, sent back as the goal's stack.
    pub stack_id: String,
    /// "Elixir / Phoenix".
    pub label: String,
    /// Null without a home stack.
    pub distance: Option<Distance>,
    /// Why it fits.
    pub reason: String,
    /// The top pick, selected by default.
    pub best: bool,
}

/// A goal stack that was not suggested.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OtherStack {
    /// The goal stack's key.
    pub stack_id: String,
    /// "Go".
    pub label: String,
}

/// The answer (`StackSuggestions` in the client).
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StackSuggestions {
    /// Who picked them.
    pub source: SuggestionSource,
    /// Set when the keyword match answered.
    pub notice: Option<String>,
    /// Up to three, best first.
    pub stacks: Vec<StackSuggestion>,
    /// Every other goal stack.
    pub others: Vec<OtherStack>,
}

impl From<domain::StackSuggestions> for StackSuggestions {
    fn from(s: domain::StackSuggestions) -> Self {
        let notice = s.notice().map(str::to_owned);
        let stacks = (s.picks.into_iter().enumerate())
            .map(|(i, p)| StackSuggestion {
                stack_id: p.value,
                label: p.label,
                distance: p.distance.map(Distance::from),
                reason: p.reason,
                best: i == 0,
            })
            .collect();
        let others = (s.others.into_iter())
            .map(|(stack_id, label)| OtherStack { stack_id, label })
            .collect();
        Self {
            source: s.source.into(),
            notice,
            stacks,
            others,
        }
    }
}
