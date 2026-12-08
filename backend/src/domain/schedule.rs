//! The study plan's outcome, derived and never tracked per day: the finish date at the plan's
//! hours, and "behind" when the study days since the plan started, times the hours a day, are
//! more than a whole day ahead of the hours done since.

use chrono::{Datelike, NaiveDate};

mod behind;
mod hours;

use behind::behind_of;
pub use hours::plan_hours;

/// The plan: hours a day, study days (0 = Sunday) and the day it started.
#[derive(Debug, Clone, PartialEq)]
pub struct StudyPlan {
    /// Hours a day.
    pub hours_per_day: f32,
    /// Study days.
    pub days: Vec<u8>,
    /// The day it started (a new path version or goal starts it again).
    pub since: NaiveDate,
}

/// What a missed day means.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Behind {
    /// "You missed 2 study days".
    pub title: String,
    /// What happened.
    pub text: String,
    /// The finish date the plan had.
    pub planned_finish: String,
    /// The finish date now.
    pub new_finish: String,
    /// The hours a day that keep the planned date, when one of the choices does.
    pub keep_date: Option<String>,
}

/// When the plan ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finish {
    /// "Thu 14 Jan", or "Done".
    pub date: String,
    /// "21 h left at 1.5 h a day, 5 days a week".
    pub text: String,
}

/// The plan's outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleStatus {
    /// "7.5 h a week".
    pub per_week: String,
    /// `None` without a built path.
    pub finish: Option<Finish>,
    /// Set after a whole missed day.
    pub behind: Option<Behind>,
}

/// "7.5 h": one decimal at most.
#[must_use]
pub fn hours_text(hours: f32) -> String {
    format!("{} h", (hours * 10.0).round() / 10.0)
}

/// "Thu 14 Jan".
#[must_use]
pub fn day_text(day: NaiveDate) -> String {
    day.format("%a %-d %b").to_string()
}

/// Whether `day` is one of `days`.
fn studies(day: NaiveDate, days: &[u8]) -> bool {
    let weekday = u8::try_from(day.weekday().num_days_from_sunday()).unwrap_or(0);
    days.contains(&weekday)
}

/// Study days from `from` (included) to `to` (not included).
#[must_use]
pub fn study_days(from: NaiveDate, to: NaiveDate, days: &[u8]) -> u32 {
    from.iter_days()
        .take_while(|d| *d < to)
        .filter(|d| studies(*d, days))
        .fold(0, |n, _| n + 1)
}

/// The study day on which `left` hours are done at `per_day`, counting `from` itself.
#[must_use]
pub fn finish_day(left: f32, per_day: f32, days: &[u8], from: NaiveDate) -> NaiveDate {
    let mut rest = left;
    let mut last = from;
    for day in from.iter_days().take(3650).filter(|d| studies(*d, days)) {
        last = day;
        rest -= per_day;
        if rest <= 1e-6 {
            break;
        }
    }
    last
}

/// The outcome on `today` with `left` hours to go (`None` without a built path) and
/// `done_since` hours done since the plan started.
#[must_use]
pub fn schedule_status(
    plan: &StudyPlan,
    today: NaiveDate,
    left: Option<f32>,
    done_since: f32,
) -> ScheduleStatus {
    let (per_day, days) = (plan.hours_per_day, &plan.days);
    #[allow(clippy::cast_precision_loss)]
    let per_week = hours_text(per_day * days.len() as f32) + " a week";
    let Some(left) = left else {
        return ScheduleStatus {
            per_week,
            finish: None,
            behind: None,
        };
    };
    if left <= 0.0 {
        let finish = Some(Finish {
            date: "Done".to_owned(),
            text: "Every step is done.".to_owned(),
        });
        return ScheduleStatus {
            per_week,
            finish,
            behind: None,
        };
    }
    let finish = finish_day(left, per_day, days, today);
    let count = days.len();
    let text = format!(
        "{} left at {} a day, {count} {} a week",
        hours_text(left),
        hours_text(per_day),
        if count == 1 { "day" } else { "days" }
    );
    #[allow(clippy::cast_precision_loss)]
    let short = study_days(plan.since, today, days) as f32 * per_day - done_since;
    let behind = behind_of(plan, today, (left, done_since, short), finish);
    ScheduleStatus {
        per_week,
        finish: Some(Finish {
            date: day_text(finish),
            text,
        }),
        behind,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 7 December 2026 is a Monday.
    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    /// 1 hour a day, Monday to Friday, since `since`.
    fn plan(since: NaiveDate) -> StudyPlan {
        StudyPlan {
            hours_per_day: 1.0,
            days: vec![1, 2, 3, 4, 5],
            since,
        }
    }

    #[test]
    fn dates_count_study_days_only() {
        assert_eq!(study_days(day(7), day(14), &[1, 2, 3, 4, 5]), 5);
        assert_eq!(finish_day(3.0, 1.0, &[1, 2, 3, 4, 5], day(7)), day(9));
        assert_eq!(
            finish_day(6.0, 1.0, &[1, 2, 3, 4, 5], day(7)),
            day(14),
            "over the weekend"
        );
        assert_eq!(day_text(day(10)), "Thu 10 Dec");
        assert_eq!(
            (hours_text(7.5), hours_text(2.0)),
            ("7.5 h".into(), "2 h".into())
        );
    }

    #[test]
    fn no_path_or_a_finished_one_has_no_date_to_reach() {
        let p = plan(day(7));
        let none = schedule_status(&p, day(7), None, 0.0);
        assert_eq!((none.per_week.as_str(), none.finish), ("5 h a week", None));
        let done = schedule_status(&p, day(7), Some(0.0), 0.0).finish.unwrap();
        assert_eq!(done.date, "Done");
    }

    #[test]
    fn on_plan_there_is_a_finish_date_and_no_notice() {
        let s = schedule_status(&plan(day(7)), day(8), Some(4.0), 1.0);
        let Finish { date, text } = s.finish.unwrap();
        assert_eq!(date, "Fri 11 Dec");
        assert_eq!(text, "4 h left at 1 h a day, 5 days a week");
        assert_eq!(s.behind, None);
        let one = StudyPlan {
            days: vec![1],
            ..plan(day(7))
        };
        let text = schedule_status(&one, day(7), Some(1.0), 0.0)
            .finish
            .unwrap()
            .text;
        assert!(text.ends_with("1 day a week"));
    }

    #[test]
    fn missed_days_move_the_finish_and_say_how_to_keep_it() {
        let s = schedule_status(&plan(day(7)), day(9), Some(5.0), 0.0);
        let behind = s.behind.unwrap();
        assert_eq!(behind.title, "You missed 2 study days");
        assert_eq!(
            (behind.planned_finish.as_str(), behind.new_finish.as_str()),
            ("Fri 11 Dec", "Tue 15 Dec")
        );
        assert_eq!(
            behind.keep_date.unwrap(),
            "To still finish Fri 11 Dec, study about 2 h a day."
        );
        let one = schedule_status(&plan(day(7)), day(8), Some(5.0), 0.0)
            .behind
            .unwrap();
        assert_eq!(one.title, "You missed 1 study day");
        let late = schedule_status(&plan(day(7)), day(21), Some(3.0), 0.0)
            .behind
            .unwrap();
        assert_eq!(late.keep_date, None, "the planned day has passed");
        let easy = schedule_status(&plan(day(7)), day(11), Some(5.0), 0.0)
            .behind
            .unwrap();
        assert_eq!(easy.keep_date, None, "the plan's own hours still make it");
    }
}
