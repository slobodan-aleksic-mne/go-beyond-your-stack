//! The notice after a whole missed study day: how far behind, the new finish date, and the
//! hours a day that would still keep the planned one.

use chrono::{Days, NaiveDate};

use super::{Behind, StudyPlan, day_text, finish_day, hours_text, study_days};
use crate::domain::user_setting::HOUR_CHOICES;

/// The notice on `today`; `(left, done_since, short)` are the hours to go, done since the plan
/// started, and missing against the plan. `None` while less than a day is missing.
pub fn behind_of(
    plan: &StudyPlan,
    today: NaiveDate,
    (left, done_since, short): (f32, f32, f32),
    finish: NaiveDate,
) -> Option<Behind> {
    let (per_day, days) = (plan.hours_per_day, &plan.days);
    if short < per_day - 1e-6 {
        return None;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let missed = (short / per_day + 1e-6).floor() as u32;
    let planned = finish_day(left + done_since, per_day, days, plan.since);
    let room = study_days(today, planned + Days::new(1), days);
    #[allow(clippy::cast_precision_loss)]
    let keep = (HOUR_CHOICES.iter().copied())
        .find(|h| room > 0 && h * room as f32 >= left - 1e-6)
        .filter(|h| *h > per_day);
    Some(Behind {
        title: format!(
            "You missed {missed} study {}",
            if missed == 1 { "day" } else { "days" }
        ),
        text: format!(
            "You're {} behind your plan, so you now finish {} instead of {}.",
            hours_text(short),
            day_text(finish),
            day_text(planned)
        ),
        planned_finish: day_text(planned),
        new_finish: day_text(finish),
        keep_date: keep.map(|h| {
            format!(
                "To still finish {}, study about {} a day.",
                day_text(planned),
                hours_text(h)
            )
        }),
    })
}
