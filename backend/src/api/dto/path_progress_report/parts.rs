//! The pieces of a progress report around "now": the step to do, the steps after it, the
//! banner for the step just done, the level dialog and the numbers.

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::domain::path_progress_report::{self as report, percent};

/// The exercise to finish before "Mark as done" unlocks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct StepExercise {
    /// What to build.
    pub prompt: String,
    /// The checks.
    pub items: Vec<String>,
}

/// The step to do now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NextStep {
    /// Its skill.
    pub skill_id: Uuid,
    /// Its name.
    pub name: String,
    /// "Tier 2 · Core · 6 h · +60 XP · Lv 1 → 3".
    pub meta: String,
    /// "Ready now" or "In progress".
    pub pill: String,
    /// Why it comes now.
    pub why: String,
    /// The link to its notes on Path.
    pub action: String,
    /// Its exercise.
    pub exercise: StepExercise,
}

impl From<report::NextStep> for NextStep {
    fn from(n: report::NextStep) -> Self {
        Self {
            skill_id: n.skill_id.0,
            name: n.name,
            meta: n.meta,
            pill: n.pill,
            why: n.why,
            action: "See where it sits on your path".into(),
            exercise: StepExercise {
                prompt: n.prompt,
                items: n.items,
            },
        }
    }
}

/// A step after the current one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AfterStep {
    /// Its skill.
    pub skill_id: Uuid,
    /// Its name.
    pub name: String,
    /// "Unlocks after Ecto · 6 h".
    pub note: String,
    /// Always true: it waits for the current one.
    pub locked: bool,
}

impl From<report::AfterStep> for AfterStep {
    fn from(a: report::AfterStep) -> Self {
        Self {
            skill_id: a.skill_id.0,
            name: a.name,
            note: a.note,
            locked: true,
        }
    }
}

/// The banner after a step is done.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DoneBanner {
    /// "Ecto is done · +60 XP".
    pub title: String,
    /// The level and what comes next.
    pub text: String,
    /// "Badge earned: Into the BEAM".
    pub badge: Option<String>,
}

impl From<report::DoneBanner> for DoneBanner {
    fn from(d: report::DoneBanner) -> Self {
        Self {
            title: d.title,
            text: d.text,
            badge: d.badge,
        }
    }
}

/// The numbers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProgressStats {
    /// Finished steps.
    pub steps_done: u32,
    /// Every step.
    pub steps_total: u32,
    /// Finished in percent.
    pub steps_percent: u32,
    /// "12 of 46 h".
    pub hours_text: String,
    /// XP earned.
    pub xp_earned: u32,
    /// XP of every step.
    pub xp_total: u32,
    /// Earned in percent.
    pub xp_percent: u32,
}

impl From<report::Stats> for ProgressStats {
    fn from(s: report::Stats) -> Self {
        let (done, total) = (s.steps_done as u64, s.steps_total as u64);
        Self {
            steps_done: u32::try_from(done).unwrap_or(u32::MAX),
            steps_total: u32::try_from(total).unwrap_or(u32::MAX),
            steps_percent: percent(done, total),
            hours_text: s.hours_text,
            xp_percent: percent(s.xp_earned.into(), s.xp_total.into()),
            xp_earned: s.xp_earned,
            xp_total: s.xp_total,
        }
    }
}
