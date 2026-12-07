//! `PathProgressReportService`: the Progress check of the current goal's path (route 50): the
//! step to do now, the steps after it, the last step done with its level check, the versions,
//! the stats, the badges and the study plan's outcome.

use std::collections::HashMap;
use std::sync::Arc;

use crate::domain::path_badge::{Badge, badges};
use crate::domain::path_progress_report::{
    AfterStep, DoneBanner, LevelChange, LevelCheck, NextStep, QuizOffer, Stats, VersionDiff,
    after_steps, done_banner, level_changes, level_check, next_step, path_change, stats_of,
    version_diffs,
};
use crate::domain::schedule::ScheduleStatus;
use crate::domain::user_gap_preview::PathChange;
use crate::domain::user_goal::HomeStackOffer;
use crate::domain::{SkillId, UserId, UserPathId};
use crate::ports::Clock;
use crate::services::journey::{Journey, Journeys};
use crate::services::{ServiceError, ServiceResult};

mod schedule;

/// One progress report.
#[derive(Debug, Clone)]
pub struct ProgressReport {
    /// The banner for the step just done.
    pub done_banner: Option<DoneBanner>,
    /// The finished stack as a home stack, for a profile without one.
    pub home_stack_offer: Option<HomeStackOffer>,
    /// False once every step is done.
    pub can_change_goal: bool,
    /// The latest change, until it is seen.
    pub path_changed: Option<PathChange>,
    /// The latest change; `None` on version 1.
    pub last_change: Option<PathChange>,
    /// The step to do now.
    pub next: Option<NextStep>,
    /// The four steps after it.
    pub after: Vec<AfterStep>,
    /// The latest version's number.
    pub version: u32,
    /// Every version, oldest first.
    pub diffs: Vec<VersionDiff>,
    /// The numbers.
    pub stats: Stats,
    /// The levels set for the path's finished skills.
    pub level_changes: Vec<LevelChange>,
    /// The path's badges.
    pub badges: Vec<Badge>,
    /// The level dialog for the skill step just done.
    pub level_check: Option<LevelCheck>,
    /// The study plan's outcome.
    pub schedule: ScheduleStatus,
}

/// The progress report use case.
#[derive(Debug)]
pub struct PathProgressReportService {
    journeys: Arc<Journeys>,
    clock: Arc<dyn Clock>,
    is_ai_configured: bool,
}

impl PathProgressReportService {
    /// A service over the journeys and the clock; `is_ai_configured` is false when
    /// `LLM_PROVIDER=failing`, so the level dialog never offers a quiz that cannot load.
    #[must_use]
    pub fn new(journeys: Arc<Journeys>, clock: Arc<dyn Clock>, is_ai_configured: bool) -> Self {
        Self {
            journeys,
            clock,
            is_ai_configured,
        }
    }

    /// The report of the current goal's path; 404 unless `path` is one of its versions.
    pub async fn list(&self, user: UserId, path: UserPathId) -> ServiceResult<ProgressReport> {
        let journey = self.journeys.open(user).await?;
        if !journey.versions.iter().any(|v| v.id == path) {
            return Err(ServiceError::NotFound("path"));
        }
        let schedule = self.schedule(user, Some(&journey)).await?;
        let levels = self.journeys.completions.levels(user).await?;
        let offer = if !self.is_ai_configured {
            QuizOffer::Unavailable
        } else if self.journeys.settings.get(user).await?.ai_assistance {
            QuizOffer::Ai
        } else {
            QuizOffer::SwitchedOff
        };
        Ok(self.report(&journey, &levels, schedule, offer))
    }

    /// Everything but the schedule; `levels` are the ones the user set for the path's skills,
    /// `offer` whether the level check can offer the AI quiz.
    fn report(
        &self,
        journey: &Journey,
        levels: &HashMap<SkillId, u8>,
        schedule: ScheduleStatus,
        offer: QuizOffer,
    ) -> ProgressReport {
        let (plan, done) = (&journey.plan, journey.done);
        let rows = journey.states();
        let last_level = (done.checked_sub(1))
            .and_then(|i| journey.steps.get(i))
            .and_then(|s| levels.get(&s.skill_id))
            .copied();
        let badges = badges(plan, &journey.steps, done);
        let new_badge = badges.iter().find(|b| b.is_new).map(|b| b.title.as_str());
        let stats = stats_of(&journey.steps, done);
        let today = self.clock.today();
        let diffs = version_diffs(
            &journey.versions,
            today,
            (plan.head_start, journey.per_week),
        );
        let next = next_step(plan, &rows, done);
        let latest = journey.versions.last();
        let last_change = (latest.zip(diffs.last()))
            .and_then(|(v, d)| path_change(v, d, next.as_ref().map(|n| n.name.clone()), &stats));
        let unseen = latest.is_some_and(|v| !v.is_change_seen);
        ProgressReport {
            done_banner: done_banner(&rows, done, last_level, new_badge),
            home_stack_offer: journey.home_stack_offer(&self.journeys.catalog),
            can_change_goal: next.is_some(),
            path_changed: last_change.clone().filter(|_| unseen),
            last_change,
            after: after_steps(&rows, done),
            version: journey.version(),
            diffs,
            level_changes: level_changes(&rows, done, levels),
            level_check: level_check(&rows, done, last_level, offer),
            badges,
            stats,
            next,
            schedule,
        }
    }
}
