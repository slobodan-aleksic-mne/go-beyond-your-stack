//! The gap card DTO (`GapCard` in the client) and its parts.

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::domain::user_gap_item::{self as gap, Tone};

/// Where a card sits in the learn-first order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct GapPriority {
    /// 1 for the first open step.
    pub rank: u32,
    /// "Start here", "Next" or "Later".
    pub label: String,
    /// Why.
    pub reason: String,
}

/// What carries over to a skill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct GapCarry {
    /// The known skill.
    pub from: String,
    /// The new one.
    pub to: String,
    /// How.
    pub text: String,
}

/// The level a step goes from and to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct GapLevel {
    /// From.
    pub from: u8,
    /// To.
    pub to: u8,
    /// "Lv 1 → 3 · 8 h".
    pub text: String,
}

/// One card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GapCard {
    /// The skill (the gap item's id).
    pub skill_id: Uuid,
    /// Its name.
    pub name: String,
    /// XP it gives.
    pub xp: u32,
    /// "graph" or "user".
    pub source: String,
    /// Always `in_gap` for a stack goal.
    pub status: String,
    /// "Locked · needs Mix & Hex".
    pub state_label: String,
    /// "ready", "locked", "done", "progress" or "partly".
    pub state_tone: String,
    /// "Unlocks Ecto".
    pub unlocks: Option<String>,
    /// What carries over.
    pub carry: Option<GapCarry>,
    /// The one new idea.
    pub new_concept: Option<String>,
    /// The levels.
    pub level: GapLevel,
    /// Finished steps cannot be removed.
    pub removable: bool,
    /// No review on a stack goal.
    pub reviewable: bool,
    /// Its place in the order; null when done.
    pub priority: Option<GapPriority>,
}

impl From<gap::GapCard> for GapCard {
    fn from(c: gap::GapCard) -> Self {
        let (from, to, text) = c.level;
        Self {
            skill_id: c.skill_id.0,
            name: c.name,
            xp: c.xp,
            source: if c.by_user { "user" } else { "graph" }.to_owned(),
            status: "in_gap".to_owned(),
            state_label: c.state_label,
            state_tone: match c.tone {
                Tone::Ready => "ready",
                Tone::Locked => "locked",
                Tone::Done => "done",
                Tone::Progress => "progress",
                Tone::Partly => "partly",
            }
            .to_owned(),
            unlocks: c.unlocks,
            carry: c.carry.map(|k| GapCarry {
                from: k.from,
                to: k.to,
                text: k.text,
            }),
            new_concept: c.new_concept,
            level: GapLevel { from, to, text },
            removable: c.removable,
            reviewable: false,
            priority: c.priority.map(|p| GapPriority {
                rank: u32::try_from(p.rank).unwrap_or(u32::MAX),
                label: p.label,
                reason: p.reason,
            }),
        }
    }
}
