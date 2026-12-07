//! `UserScheduleRestartService`: "Recalculate" (route 59) starts the study plan again from
//! today, keeping its hours and days; finished work stays counted.

use std::sync::Arc;

use crate::domain::UserId;
use crate::domain::schedule::ScheduleStatus;
use crate::services::ServiceResult;
use crate::services::journey::Journeys;
use crate::services::path_progress_report::PathProgressReportService;

/// The restart use case.
#[derive(Debug)]
pub struct UserScheduleRestartService {
    journeys: Arc<Journeys>,
    reports: Arc<PathProgressReportService>,
}

impl UserScheduleRestartService {
    /// A service over the journeys and the progress reports (which own the schedule).
    #[must_use]
    pub fn new(journeys: Arc<Journeys>, reports: Arc<PathProgressReportService>) -> Self {
        Self { journeys, reports }
    }

    /// Starts the plan again from today and returns its outcome; 404 for an unknown user.
    pub async fn create(&self, user: UserId) -> ServiceResult<ScheduleStatus> {
        self.journeys.settings.restart_plan(user).await?;
        let journey = self.journeys.latest(user).await?;
        self.reports.schedule(user, journey.as_ref()).await
    }
}
