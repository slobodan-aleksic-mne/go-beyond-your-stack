//! The week plan on Path: this week and next, filled with the open steps at the plan's hours a
//! week, and what comes after.

use crate::domain::stack_plan::states::{StepState, StepStatus};
use crate::domain::user_path::weeks_text;
use crate::domain::{SkillId, StudyTime};

/// A step's part of one week.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekItem {
    /// The skill.
    pub skill_id: SkillId,
    /// Its short name.
    pub name: String,
    /// "Start · 4 of 6 h".
    pub text: String,
}

/// This week and next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekPlan {
    /// Study time a week.
    pub per_week: StudyTime,
    /// ("This week", its study time, items).
    pub weeks: Vec<(String, StudyTime, Vec<WeekItem>)>,
    /// "Then: 30 h more · about 5 weeks".
    pub later: String,
}

/// The week plan of the open steps among `states`; `None` when none of them has hours.
#[must_use]
pub fn week_plan(states: &[StepState], per_week: StudyTime) -> Option<WeekPlan> {
    let is_open = |s: &&StepState| s.status != StepStatus::Done && s.step.hours > 0;
    let mut work = states.iter().filter(is_open).peekable();
    work.peek()?;
    let per_week = per_week.max(StudyTime::HALF_HOUR);
    // What the weeks before did of the step at the front.
    let mut spent = StudyTime::ZERO;
    let mut weeks = Vec::new();
    for label in ["This week", "Next week"] {
        let mut left = per_week;
        let mut items = Vec::new();
        while let Some(next) = work.peek().filter(|_| left > StudyTime::ZERO) {
            let (step, time) = (&next.step, next.step.time());
            let take = left.min(time.minus(spent));
            let is_last = spent + take == time;
            let text = match (spent == StudyTime::ZERO, is_last) {
                (true, true) => format!("Start and finish · {take}"),
                (true, false) => format!("Start · {} of {time}", take.number()),
                (false, true) => format!("Finish · {take}"),
                (false, false) => format!("Continue · {take}"),
            };
            items.push(WeekItem {
                skill_id: step.skill_id,
                name: step.short.clone(),
                text,
            });
            left = left.minus(take);
            spent = spent + take;
            if is_last {
                work.next();
                spent = StudyTime::ZERO;
            }
        }
        if !items.is_empty() {
            weeks.push((label.to_owned(), per_week.minus(left), items));
        }
    }
    let rest = work.map(|s| s.step.time()).sum::<StudyTime>().minus(spent);
    let later = if rest > StudyTime::ZERO {
        format!("Then: {rest} more · {}", weeks_text(rest, per_week))
    } else {
        "Then: the capstone".to_owned()
    };
    Some(WeekPlan {
        per_week,
        weeks,
        later,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::Trail;
    use crate::domain::stack_plan::states::states_of;
    use crate::domain::stack_plan::steps::tests::sample;

    #[test]
    fn a_short_week_starts_a_step_and_the_next_finishes_it() {
        let states = states_of(&Trail::new(sample(), 0), false);
        let plan = week_plan(&states, StudyTime::from_hours(5)).unwrap();
        assert_eq!(plan.weeks.len(), 2);
        assert_eq!(plan.weeks[0].2[0].text, "Start · 5 of 8 h");
        assert_eq!(plan.weeks[1].2[0].text, "Finish · 3 h");
        let slow = week_plan(&states, StudyTime::from_hours(3)).unwrap();
        assert_eq!(slow.weeks[1].2[0].text, "Continue · 3 h", "2 h are left");
        assert!(plan.later.starts_with("Then: "), "{}", plan.later);
        assert!(plan.later.contains("h more"));
    }

    #[test]
    fn a_long_week_holds_everything_and_then_the_capstone() {
        let states = states_of(&Trail::new(sample(), 0), false);
        let plan = week_plan(&states, StudyTime::from_hours(100)).unwrap();
        assert_eq!(plan.weeks.len(), 1, "next week has nothing left");
        assert_eq!(plan.weeks[0].2[0].text, "Start and finish · 8 h");
        assert_eq!(plan.later, "Then: the capstone");
    }

    #[test]
    fn only_the_capstone_left_has_no_week_plan() {
        let states = states_of(&Trail::new(sample()[..4].to_vec(), 3), false);
        assert_eq!(week_plan(&states, StudyTime::from_hours(10)), None);
    }
}
