//! The study plan's outcome on Progress and after "Recalculate": hours left, hours done since
//! the plan started, and the finish date they give.

use chrono::NaiveDate;

use super::PathProgressReportService;
use crate::domain::UserId;
use crate::domain::path_progress_report::plan_hours;
use crate::domain::schedule::{ScheduleStatus, StudyPlan, schedule_status};
use crate::domain::skill_checklist_item::items_of;
use crate::services::ServiceResult;
use crate::services::journey::Journey;

impl PathProgressReportService {
    /// The study plan's outcome for `journey` (the user's current one, if any): it runs from
    /// the later of its own start and the latest version (a new version starts it again).
    /// Without a built path there is no finish date.
    pub async fn schedule(
        &self,
        user: UserId,
        journey: Option<&Journey>,
    ) -> ServiceResult<ScheduleStatus> {
        let settings = self.journeys.settings.get(user).await?;
        let started = self.journeys.settings.plan_start(user).await?;
        let built = journey.and_then(|j| j.versions.last());
        let since = built.map_or(started, |v| v.created_at.date_naive().max(started));
        let plan = StudyPlan {
            hours_per_day: settings.study_hours,
            days: settings.study_days,
            since,
        };
        let hours = match journey.filter(|j| j.is_built()) {
            Some(j) => Some(self.hours(j, since).await?),
            None => None,
        };
        let (left, done_since) = hours.map_or((None, 0.0), |(l, d)| (Some(l), d));
        Ok(schedule_status(&plan, self.clock.today(), left, done_since))
    }

    /// `(left, done_since)` for a built path, counting the current step's ticked share.
    async fn hours(&self, journey: &Journey, since: NaiveDate) -> ServiceResult<(f32, f32)> {
        let user = journey.user.id;
        let completions = &self.journeys.completions;
        let share = match journey.steps.get(journey.done) {
            Some(step) => {
                let count = items_of(&journey.plan, step).len().max(1);
                let ticked = completions.ticked(user, step.skill_id).await?;
                #[allow(clippy::cast_precision_loss)]
                let share = (ticked.len() as f32 / count as f32).min(1.0);
                share
            }
            None => 0.0,
        };
        let finished = completions.done_since(user, since).await?;
        Ok(plan_hours(&journey.steps, journey.done, share, &finished))
    }
}
