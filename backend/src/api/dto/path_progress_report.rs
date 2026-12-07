//! DTOs for `/api/v1/users/{user_id}/paths/{path_id}/progress-reports` (route 50).

use serde::Serialize;
use ts_rs::TS;

use crate::api::dto::path_badge::PathBadgeList;
use crate::api::dto::user_gap_preview::UserGapPreview;
use crate::api::dto::user_goal::HomeStackOffer;
use crate::api::dto::user_schedule_restart::UserScheduleRestart;
use crate::services::path_progress_report::ProgressReport;

mod changes;
mod level;
mod parts;

pub use changes::{DiffImpact, DiffRow, PathChanges, VersionDiff};
pub use level::{LevelChange, LevelCheck, LevelOption, LevelQuiz};
pub use parts::{AfterStep, DoneBanner, NextStep, ProgressStats, StepExercise};

/// One progress report (`ProgressView` in the client).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PathProgressReport {
    /// The banner for the step just done.
    pub done_banner: Option<DoneBanner>,
    /// The finished stack as a home stack, for a profile without one.
    pub home_stack_offer: Option<HomeStackOffer>,
    /// False once every step is done.
    pub can_change_goal: bool,
    /// The latest change, until it is seen.
    pub path_changed: Option<UserGapPreview>,
    /// The latest change; null on version 1.
    pub last_change: Option<UserGapPreview>,
    /// The step to do now.
    pub next: Option<NextStep>,
    /// The four steps after it.
    pub after: Vec<AfterStep>,
    /// Every version.
    pub changes: PathChanges,
    /// The numbers.
    pub stats: ProgressStats,
    /// The levels set for the path's finished skills.
    pub level_changes: Vec<LevelChange>,
    /// The path's badges.
    pub badges: PathBadgeList,
    /// The level dialog for the skill step just done.
    pub level_check: Option<LevelCheck>,
    /// The study plan's outcome.
    pub schedule: UserScheduleRestart,
}

/// The path's report, as a list of one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PathProgressReportList {
    /// The report.
    pub items: Vec<PathProgressReport>,
}

impl From<ProgressReport> for PathProgressReport {
    fn from(r: ProgressReport) -> Self {
        Self {
            done_banner: r.done_banner.map(DoneBanner::from),
            home_stack_offer: r.home_stack_offer.map(HomeStackOffer::from),
            can_change_goal: r.can_change_goal,
            path_changed: r.path_changed.map(UserGapPreview::from),
            last_change: r.last_change.map(UserGapPreview::from),
            next: r.next.map(NextStep::from),
            after: r.after.into_iter().map(AfterStep::from).collect(),
            changes: PathChanges::of(r.version, r.diffs),
            stats: r.stats.into(),
            level_changes: r.level_changes.into_iter().map(LevelChange::from).collect(),
            // Progress lists them without a title: the goal is the page's.
            badges: PathBadgeList::of(String::new(), r.badges),
            level_check: r.level_check.map(LevelCheck::from),
            schedule: r.schedule.into(),
        }
    }
}
