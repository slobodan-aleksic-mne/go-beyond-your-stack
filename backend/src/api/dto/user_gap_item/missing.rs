//! The list of missing skills on the gap.

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::domain::user_gap_item::MissingSkill;

/// One skill missing for the goal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GapMissingSkill {
    /// The skill, and the gap item's id.
    pub skill_id: Uuid,
    /// Its place in the learning order, from 1.
    pub rank: u32,
    /// Its name.
    pub name: String,
    /// "Lv 1 → 3", or "New → Lv 3".
    pub level: String,
    /// "12 h".
    pub hours: String,
    /// "Elixir / Phoenix", "Backend Engineer", "Your project" or "Added by you".
    pub origin: String,
}

/// Every skill missing for the goal, in learning order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct GapMissing {
    /// "8 skills missing for Elixir / Phoenix".
    pub title: String,
    /// The skills.
    pub items: Vec<GapMissingSkill>,
}

impl GapMissing {
    /// The list of `skills` for the goal `goal`.
    pub(super) fn of(goal: &str, skills: Vec<MissingSkill>) -> Self {
        let title = match skills.len() {
            0 => format!("No skills missing for {goal}"),
            1 => format!("1 skill missing for {goal}"),
            n => format!("{n} skills missing for {goal}"),
        };
        let items = (1..).zip(skills).map(|(rank, s)| GapMissingSkill {
            skill_id: s.skill_id.0,
            rank,
            name: s.name,
            level: match s.from {
                0 => format!("New → Lv {}", s.to),
                from => format!("Lv {from} → {}", s.to),
            },
            hours: format!("{} h", s.hours),
            origin: s.origin,
        });
        Self {
            title,
            items: items.collect(),
        }
    }
}
