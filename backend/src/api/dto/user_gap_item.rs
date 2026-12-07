//! DTOs for `/api/v1/users/{user_id}/gap-items` (routes 40–43).

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::api::dto::user_goal::Distance;

mod card;
mod edit;
mod missing;
mod review;
mod tree;
mod view;

pub use card::{GapCard, GapCarry, GapLevel, GapPriority};
pub use edit::{
    GapItemStatus, UserGapItemCreate, UserGapItemDelete, UserGapItemSaved, UserGapItemUpdate,
};
pub use missing::{GapMissing, GapMissingSkill};
pub use review::{GapReview, UserGapItem};
pub use tree::{SkillTree, SkillTreeColumn, SkillTreeEdge, SkillTreeNode, SkillTreeNodeState};

/// The gap's header.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GapQuest {
    /// "Python / Django → Elixir / Phoenix".
    pub title: String,
    /// "Role · …" for a role or project goal.
    pub goal_label: Option<String>,
    /// "Far · hard quest".
    pub tier_label: String,
    /// How far.
    pub tier: Distance,
    /// Study hours.
    pub hours: u32,
    /// XP of every skill.
    pub xp_total: u32,
    /// XP earned.
    pub xp_earned: u32,
    /// Earned in percent.
    pub xp_percent: u8,
    /// Head start in percent.
    pub head_start: u8,
    /// "About 3 weeks · 36 h".
    pub estimate: String,
}

/// Cards of one tier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct GapGroup {
    /// "tier1".
    pub id: String,
    /// "Tier 1 · Foundations".
    pub title: String,
    /// "3 skills · 240 XP".
    pub meta: String,
    /// Its cards.
    pub cards: Vec<GapCard>,
}

/// The learn-first order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct GapOrder {
    /// "A → B → C".
    pub text: String,
    /// Always "graph" for a stack goal.
    pub source: String,
    /// How it was ordered.
    pub note: String,
}

/// The first open step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GapStart {
    /// The skill.
    pub skill_id: Uuid,
    /// Its short name.
    pub name: String,
    /// Why it comes first.
    pub text: String,
}

/// A skill that can be added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GapAddable {
    /// The skill.
    pub skill_id: Uuid,
    /// Its name.
    pub name: String,
}

/// The gap of a stack goal (`StackGap` in the client).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StackGap {
    /// Skills can be added or removed.
    pub editable: bool,
    /// The header.
    pub quest: GapQuest,
    /// "generate" before the path, "continue" after.
    pub action: String,
    /// Why edits behave as they do now.
    pub lock_note: Option<String>,
    /// Every skill missing for the goal.
    pub missing: GapMissing,
    /// The skill tree.
    pub tree: SkillTree,
    /// The learn-first order.
    pub order: Option<GapOrder>,
    /// Tier 1 and Tier 2.
    pub groups: Vec<GapGroup>,
    /// The first open step.
    pub start_here: Option<GapStart>,
    /// A project's suggestions; null for a stack or role goal.
    pub review: Option<GapReview>,
    /// Skills that can be added.
    pub addable: Vec<GapAddable>,
}

/// The gap with no goal yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct EmptyGap {
    /// The heading.
    pub title: String,
    /// What to do.
    pub text: String,
}

/// `GapView` in the client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "mode", rename_all = "lowercase")]
#[ts(export)]
pub enum UserGapItemList {
    /// A goal's gap.
    Stack(Box<StackGap>),
    /// No goal yet.
    Empty(EmptyGap),
}
