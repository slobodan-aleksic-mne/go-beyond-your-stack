//! The path's week plan and timeline.

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::views::user_path::timeline::{self as line, TimelineState};
use crate::views::user_path::week as path;

/// A step's part of a week.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WeekItem {
    /// The skill.
    pub skill_id: Uuid,
    /// Its short name.
    pub name: String,
    /// "Start · 4 of 6 h".
    pub text: String,
}

/// One week.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Week {
    /// "This week".
    pub label: String,
    /// Hours planned.
    pub hours: f64,
    /// What is done in it.
    pub items: Vec<WeekItem>,
}

/// This week and next.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WeekPlan {
    /// Hours a week.
    pub hours_per_week: f64,
    /// The weeks.
    pub weeks: Vec<Week>,
    /// "Then: 30 h more · about 5 weeks".
    pub later: String,
}

impl From<path::WeekPlan> for WeekPlan {
    fn from(p: path::WeekPlan) -> Self {
        Self {
            hours_per_week: p.per_week.into(),
            weeks: p
                .weeks
                .into_iter()
                .map(|(label, hours, items)| Week {
                    label,
                    hours: hours.into(),
                    items: items
                        .into_iter()
                        .map(|i| WeekItem {
                            skill_id: i.skill_id.0,
                            name: i.name,
                            text: i.text,
                        })
                        .collect(),
                })
                .collect(),
            later: p.later,
        }
    }
}

/// One point on the timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TimelineItem {
    /// The skill.
    pub id: Uuid,
    /// Its name.
    pub name: String,
    /// "Now · 6 h".
    pub caption: String,
    /// "known", "done", "current", "locked" or "goal".
    pub state: String,
    /// "You have", "Tier 1", "Tier 2", "Capstone".
    pub group: String,
    /// Steps open on click.
    pub is_step: bool,
}

impl From<line::TimelineItem> for TimelineItem {
    fn from(i: line::TimelineItem) -> Self {
        Self {
            id: i.id.0,
            name: i.name,
            caption: i.caption,
            state: match i.state {
                TimelineState::Known => "known",
                TimelineState::Done => "done",
                TimelineState::Current => "current",
                TimelineState::Locked => "locked",
                TimelineState::Goal => "goal",
            }
            .to_owned(),
            group: i.group,
            is_step: i.is_step,
        }
    }
}
