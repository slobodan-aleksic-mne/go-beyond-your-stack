//! A project's suggestions on the gap (`ReviewItem` in the client).

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use super::GapItemStatus;
use crate::api::dto::stack_suggestion::SuggestionSource;
use crate::domain::project_skill::{ProjectSkill, ReviewStatus};
use crate::domain::user_gap_item as gap;

/// One suggested skill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserGapItem {
    /// The skill, and the item's id.
    pub skill_id: Uuid,
    /// Its name.
    pub name: String,
    /// Why the project needs it.
    pub note: String,
    /// Who suggested it.
    pub source: SuggestionSource,
    /// Where its review stands.
    pub status: GapItemStatus,
}

/// The review list of a project goal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct GapReview {
    /// What to do, or why the list is empty.
    pub text: String,
    /// Set when the fallback made the suggestions.
    pub notice: Option<String>,
    /// "2 to review · 1 approved".
    pub counts: String,
    /// The suggestions, most important first.
    pub items: Vec<UserGapItem>,
}

impl From<ReviewStatus> for GapItemStatus {
    fn from(status: ReviewStatus) -> Self {
        match status {
            ReviewStatus::Suggested => Self::Suggested,
            ReviewStatus::Approved => Self::Approved,
            // Taken out of the gap again: shown as rejected, so it can be undone.
            ReviewStatus::Rejected | ReviewStatus::Removed => Self::Rejected,
        }
    }
}

impl From<GapItemStatus> for ReviewStatus {
    fn from(status: GapItemStatus) -> Self {
        match status {
            GapItemStatus::Suggested => Self::Suggested,
            GapItemStatus::Approved => Self::Approved,
            GapItemStatus::Rejected => Self::Rejected,
        }
    }
}

impl From<ProjectSkill> for UserGapItem {
    fn from(s: ProjectSkill) -> Self {
        Self {
            skill_id: s.skill_id.0,
            name: s.name,
            note: s.reason,
            source: s.source.into(),
            status: s.status.into(),
        }
    }
}

impl From<gap::GapReview> for GapReview {
    fn from(r: gap::GapReview) -> Self {
        Self {
            text: r.text.to_owned(),
            notice: r.notice.map(str::to_owned),
            counts: r.counts,
            items: r.items.into_iter().map(UserGapItem::from).collect(),
        }
    }
}
