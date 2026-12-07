//! The path page of a journey: its summary, tiers, week plan and timeline, at the latest
//! version.

use crate::domain::stack_catalog::StackCatalog;
use crate::domain::stack_plan::states::StepStatus;
use crate::domain::user_goal::weeks_text;
use crate::domain::user_path::timeline::{TimelineItem, timeline};
use crate::domain::user_path::view::{PathTier, path_tiers};
use crate::domain::user_path::week::{WeekPlan, week_plan};
use crate::domain::{SkillId, UserPath};
use crate::services::journey::Journey;
use crate::services::user_gap_item::gap_of;

/// The numbers at the top of Path.
#[derive(Debug, Clone, PartialEq)]
pub struct PathSummary {
    /// Finished steps.
    pub done: usize,
    /// Every step.
    pub total: usize,
    /// XP earned.
    pub xp_earned: u32,
    /// XP of every step.
    pub xp_total: u32,
    /// Study hours left.
    pub hours_left: u32,
    /// "about 3 weeks".
    pub weeks_left: String,
    /// Hours a week.
    pub per_week: f32,
}

/// A path as Path shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct PathPage {
    /// The latest version.
    pub version: UserPath,
    /// "Python / Django → Elixir / Phoenix".
    pub goal_title: String,
    /// The AI writes the steps' notes (it is on and can answer); else the template.
    pub ai_notes: bool,
    /// "Your path changed just now: version 1 → 2."; `None` once seen.
    pub change_note: Option<String>,
    /// The numbers.
    pub summary: PathSummary,
    /// The current step: (skill, "Continue: Ecto").
    pub continue_step: Option<(SkillId, String)>,
    /// This week and next; `None` once only the capstone is left.
    pub week_plan: Option<WeekPlan>,
    /// Tiers with steps.
    pub tiers: Vec<PathTier>,
    /// Known skills, then the steps.
    pub timeline: Vec<TimelineItem>,
}

/// The page of `journey` at `version`, its latest; `ai_notes` says who writes the notes.
#[must_use]
pub fn page_of(
    journey: &Journey,
    catalog: &StackCatalog,
    version: UserPath,
    ai_notes: bool,
) -> PathPage {
    let states = journey.states();
    let gap = gap_of(journey, catalog);
    let finished: Vec<_> = states
        .iter()
        .filter(|s| s.status == StepStatus::Done)
        .collect();
    let total_hours: u32 = states.iter().map(|s| u32::from(s.step.hours)).sum();
    let hours_left = total_hours
        - finished
            .iter()
            .map(|s| u32::from(s.step.hours))
            .sum::<u32>();
    let change_note = (version.number > 1 && !version.is_change_seen).then(|| {
        format!(
            "Your path changed just now: version {} → {}.",
            version.number - 1,
            version.number
        )
    });
    PathPage {
        goal_title: gap.quest.title.clone(),
        ai_notes,
        change_note,
        summary: PathSummary {
            done: journey.done,
            total: states.len(),
            xp_earned: finished.iter().map(|s| s.step.xp()).sum(),
            xp_total: states.iter().map(|s| s.step.xp()).sum(),
            hours_left,
            weeks_left: if hours_left > 0 {
                weeks_text(hours_left, journey.per_week)
            } else {
                "the capstone is left".to_owned()
            },
            per_week: journey.per_week,
        },
        continue_step: states
            .get(journey.done)
            .map(|s| (s.step.skill_id, format!("Continue: {}", s.step.short))),
        week_plan: week_plan(
            states.get(journey.done..).unwrap_or_default(),
            journey.per_week,
        ),
        tiers: path_tiers(&states),
        timeline: timeline(&journey.plan, &states, &gap.tree),
        version,
    }
}
