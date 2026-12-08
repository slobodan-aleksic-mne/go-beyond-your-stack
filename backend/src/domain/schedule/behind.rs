//! The notice after a whole missed study day: how far behind, the new finish date, and the
//! hours a day that would still keep the planned one.

use chrono::{Days, NaiveDate};

use super::{Behind, StudyPlan, day_text, finish_day, study_days};
use crate::domain::StudyTime;
use crate::domain::user_setting::HOUR_CHOICES;

/// The notice on `today`; `(left, done_since, short)` are the time to go, done since the plan
/// started, and missing against the plan. `None` while less than a day is missing.
pub fn behind_of(
    plan: &StudyPlan,
    today: NaiveDate,
    (left, done_since, short): (StudyTime, StudyTime, StudyTime),
    finish: NaiveDate,
) -> Option<Behind> {
    let (per_day, days) = (plan.per_day, &plan.days);
    if short < per_day {
        return None;
    }
    let missed = short.whole_times(per_day);
    let planned = finish_day(left + done_since, per_day, days, plan.since);
    let room = study_days(today, planned + Days::new(1), days);
    let keep = (HOUR_CHOICES.iter().copied())
        .find(|h| *h * room >= left)
        .filter(|h| *h > per_day);
    Some(Behind {
        title: format!(
            "You missed {missed} study {}",
            if missed == 1 { "day" } else { "days" }
        ),
        text: format!(
            "You're {short} behind your plan, so you now finish {} instead of {}.",
            day_text(finish),
            day_text(planned)
        ),
        planned_finish: day_text(planned),
        new_finish: day_text(finish),
        keep_date: keep.map(|h| {
            format!(
                "To still finish {}, study about {h} a day.",
                day_text(planned)
            )
        }),
    })
}
