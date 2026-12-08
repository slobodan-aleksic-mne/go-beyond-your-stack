//! The gap view of a stack goal: quest header, skill tree, cards per tier, the learn-first
//! order and the skills that can still be added.

use super::card::GapCard;
use super::review::GapReview;
use crate::domain::user_gap_item::MissingSkill;
use crate::domain::{SkillId, StackDistance};
use crate::views::skill_tree::SkillTree;

/// How a card's state is coloured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Can start now.
    Ready,
    /// Waits for other steps.
    Locked,
    /// Finished.
    Done,
    /// The current step.
    Progress,
    /// Partly known.
    Partly,
}

/// Where a card sits in the learn-first order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GapPriority {
    /// 1 for the first open step.
    pub rank: usize,
    /// "Start here", "Next" or "Later".
    pub label: String,
    /// Why it comes there.
    pub reason: String,
}

/// The gap's header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quest {
    /// "Python / Django → Elixir / Phoenix".
    pub title: String,
    /// "Role · Backend Engineer · Rust / Axum" for a role or project goal.
    pub goal_label: Option<String>,
    /// How far the goal is.
    pub tier: StackDistance,
    /// Study hours of every skill step.
    pub hours: u32,
    /// XP of every skill step.
    pub xp_total: u32,
    /// XP of the finished ones.
    pub xp_earned: u32,
    /// Head start in percent.
    pub head_start: u8,
    /// "About 3 weeks · 12 of 36 h left".
    pub estimate: String,
}

/// Cards of one tier.
#[derive(Debug, Clone, PartialEq, Eq)]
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

/// The gap of a stack goal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GapView {
    /// Skills can be added or removed.
    pub editable: bool,
    /// The header.
    pub quest: Quest,
    /// The latest path version (0 before the path is built): sent back with every edit.
    pub version: u32,
    /// The path is built: continue it; else generate it.
    pub built: bool,
    /// Why edits behave as they do now.
    pub lock_note: Option<String>,
    /// The goal the list names, and the skills missing for it.
    pub missing: (String, Vec<MissingSkill>),
    /// The skill tree.
    pub tree: SkillTree,
    /// The open steps in order, "A → B → C", and how it was ordered.
    pub order: Option<(String, String)>,
    /// Tier 1 and Tier 2.
    pub groups: Vec<GapGroup>,
    /// The first open step: (skill, short name, why).
    pub start_here: Option<(SkillId, String, String)>,
    /// A project's suggestions; `None` for a stack or role goal.
    pub review: Option<GapReview>,
    /// Skills that can be added: (skill, name).
    pub addable: Vec<(SkillId, String)>,
}
