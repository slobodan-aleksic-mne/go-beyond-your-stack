//! DTOs for `/api/v1/users/{user_id}/paths` (routes 45–48).

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::services::user_path::PathPage;

mod parts;
mod version;
mod week;

pub use parts::{PathStep, PathStepStatus, PathTier};
pub use version::{UserPathItem, UserPathList, UserPathSeen, UserPathUpdate};
pub use week::{TimelineItem, Week, WeekItem, WeekPlan};

/// The numbers at the top of Path.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PathSummary {
    /// Finished steps.
    pub done_steps: u32,
    /// Every step.
    pub total_steps: u32,
    /// Finished in percent.
    pub steps_percent: u32,
    /// XP earned.
    pub xp_earned: u32,
    /// XP of every step.
    pub xp_total: u32,
    /// Earned in percent.
    pub xp_percent: u32,
    /// Study hours left.
    pub hours_left: u32,
    /// "about 3 weeks".
    pub weeks_left: String,
    /// Hours a week.
    pub hours_per_week: f32,
}

/// The current step's button.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ContinueStep {
    /// The skill.
    pub skill_id: Uuid,
    /// "Continue: Ecto".
    pub label: String,
}

/// One path version and its view (`Path` in the client).
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserPath {
    /// The version.
    pub id: Uuid,
    /// Its number.
    pub version_number: u32,
    /// "Python / Django → Elixir / Phoenix".
    pub goal_title: String,
    /// "updated 7 Dec".
    pub updated: String,
    /// Who ordered the steps.
    pub order_source: String,
    /// Who wrote the notes.
    pub notes_source: String,
    /// The numbers.
    pub summary: PathSummary,
    /// The current step.
    pub continue_step: Option<ContinueStep>,
    /// "Your path changed just now: version 1 → 2."; null once seen.
    pub change_note: Option<String>,
    /// This week and next; null when only the capstone is left.
    pub week_plan: Option<WeekPlan>,
    /// Tiers with steps.
    pub tiers: Vec<PathTier>,
    /// Known skills, then the steps.
    pub timeline: Vec<TimelineItem>,
}

/// `part` of `whole` in percent.
fn percent(part: u32, whole: u32) -> u32 {
    (part * 100 + whole / 2).checked_div(whole).unwrap_or(0)
}

/// A count as the client's number.
fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

impl From<PathPage> for UserPath {
    fn from(p: PathPage) -> Self {
        let s = p.summary;
        let (done, total) = (count(s.done), count(s.total));
        Self {
            id: p.version.id.0,
            version_number: p.version.number,
            goal_title: p.goal_title,
            updated: format!("updated {}", p.version.created_at.format("%-d %b")),
            order_source: "graph".into(),
            notes_source: if p.ai_notes { "ai" } else { "template" }.into(),
            summary: PathSummary {
                done_steps: done,
                total_steps: total,
                steps_percent: percent(done, total),
                xp_earned: s.xp_earned,
                xp_total: s.xp_total,
                xp_percent: percent(s.xp_earned, s.xp_total),
                hours_left: s.hours_left,
                weeks_left: s.weeks_left,
                hours_per_week: s.per_week,
            },
            continue_step: p.continue_step.map(|(id, label)| ContinueStep {
                skill_id: id.0,
                label,
            }),
            change_note: p.change_note,
            week_plan: p.week_plan.map(WeekPlan::from),
            tiers: p.tiers.into_iter().map(PathTier::from).collect(),
            timeline: p.timeline.into_iter().map(TimelineItem::from).collect(),
        }
    }
}
