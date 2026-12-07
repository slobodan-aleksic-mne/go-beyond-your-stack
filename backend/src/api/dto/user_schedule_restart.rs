//! DTOs for `/api/v1/users/{user_id}/schedule-restarts` (route 59), also the `schedule` of
//! every progress report.

use serde::Serialize;
use ts_rs::TS;

use crate::domain::schedule::{Behind, Finish, ScheduleStatus};

/// The finish date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ScheduleFinish {
    /// "Thu 14 Jan", or "Done".
    pub date: String,
    /// "21 h left at 1.5 h a day, 5 days a week".
    pub text: String,
}

/// The notice after a whole missed study day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ScheduleBehind {
    /// "You missed 2 study days".
    pub title: String,
    /// What happened.
    pub text: String,
    /// The finish date the plan had.
    pub planned_finish: String,
    /// The finish date now.
    pub new_finish: String,
    /// The hours a day that keep the planned date; null when none of the choices does.
    pub keep_date: Option<String>,
}

/// The study plan's outcome (`ScheduleStatus` in the client).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserScheduleRestart {
    /// "7.5 h a week".
    pub per_week: String,
    /// Null without a built path.
    pub finish: Option<ScheduleFinish>,
    /// Set after a whole missed study day.
    pub behind: Option<ScheduleBehind>,
}

impl From<Finish> for ScheduleFinish {
    fn from(f: Finish) -> Self {
        Self {
            date: f.date,
            text: f.text,
        }
    }
}

impl From<Behind> for ScheduleBehind {
    fn from(b: Behind) -> Self {
        Self {
            title: b.title,
            text: b.text,
            planned_finish: b.planned_finish,
            new_finish: b.new_finish,
            keep_date: b.keep_date,
        }
    }
}

impl From<ScheduleStatus> for UserScheduleRestart {
    fn from(s: ScheduleStatus) -> Self {
        Self {
            per_week: s.per_week,
            finish: s.finish.map(ScheduleFinish::from),
            behind: s.behind.map(ScheduleBehind::from),
        }
    }
}
