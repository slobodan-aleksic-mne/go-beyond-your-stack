//! The week plan on Path: this week and next, filled with the open steps at the plan's hours a
//! week, and what comes after.

use crate::domain::SkillId;
use crate::domain::stack_plan::states::StepState;
use crate::domain::user_goal::weeks_text;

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
#[derive(Debug, Clone, PartialEq)]
pub struct WeekPlan {
    /// Hours a week.
    pub per_week: f32,
    /// ("This week", hours, items).
    pub weeks: Vec<(String, f32, Vec<WeekItem>)>,
    /// "Then: 30 h more · about 5 weeks".
    pub later: String,
}

/// Rounded to one decimal.
fn tenth(h: f32) -> f32 {
    (h * 10.0).round() / 10.0
}

/// The week plan of the open steps; `None` when no step has hours left.
#[must_use]
pub fn week_plan(open: &[StepState], per_week: f32) -> Option<WeekPlan> {
    let work: Vec<&StepState> = open.iter().filter(|s| s.step.hours > 0).collect();
    if work.is_empty() {
        return None;
    }
    let per_week = per_week.max(0.5);
    let (mut i, mut spent) = (0usize, 0f32);
    let mut weeks = Vec::new();
    for label in ["This week", "Next week"] {
        let mut left = per_week;
        let mut items = Vec::new();
        while let Some(next) = work.get(i).filter(|_| left > 0.0) {
            let hours = f32::from(next.step.hours);
            let take = left.min(hours - spent);
            let text = match (spent == 0.0, (take - hours).abs() < f32::EPSILON) {
                (true, true) => format!("Start and finish · {} h", tenth(take)),
                (true, false) => format!("Start · {} of {hours} h", tenth(take)),
                _ if spent + take >= hours - f32::EPSILON => format!("Finish · {} h", tenth(take)),
                _ => format!("Continue · {} h", tenth(take)),
            };
            items.push(WeekItem {
                skill_id: next.step.skill_id,
                name: next.step.short.clone(),
                text,
            });
            left -= take;
            spent += take;
            if spent >= hours - f32::EPSILON {
                (i, spent) = (i + 1, 0.0);
            }
        }
        if !items.is_empty() {
            weeks.push((label.to_owned(), tenth(per_week - left), items));
        }
    }
    let rest: f32 = work
        .iter()
        .skip(i)
        .map(|s| f32::from(s.step.hours))
        .sum::<f32>()
        - spent;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let later = if rest > 0.0 {
        format!(
            "Then: {} h more · {}",
            tenth(rest),
            weeks_text(rest.ceil() as u32, per_week)
        )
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
    use crate::domain::stack_plan::states::states_of;
    use crate::domain::stack_plan::steps::tests::sample;

    #[test]
    fn a_short_week_starts_a_step_and_the_next_finishes_it() {
        let states = states_of(&sample(), 0, false);
        let plan = week_plan(&states, 5.0).unwrap();
        assert_eq!(plan.weeks.len(), 2);
        assert_eq!(plan.weeks[0].2[0].text, "Start · 5 of 8 h");
        assert_eq!(plan.weeks[1].2[0].text, "Finish · 3 h");
        let slow = week_plan(&states, 3.0).unwrap();
        assert_eq!(slow.weeks[1].2[0].text, "Continue · 3 h", "2 h are left");
        assert!(plan.later.starts_with("Then: "), "{}", plan.later);
        assert!(plan.later.contains("h more"));
    }

    #[test]
    fn a_long_week_holds_everything_and_then_the_capstone() {
        let states = states_of(&sample(), 0, false);
        let plan = week_plan(&states, 100.0).unwrap();
        assert_eq!(plan.weeks.len(), 1, "next week has nothing left");
        assert_eq!(plan.weeks[0].2[0].text, "Start and finish · 8 h");
        assert_eq!(plan.later, "Then: the capstone");
    }

    #[test]
    fn only_the_capstone_left_has_no_week_plan() {
        let states = states_of(&sample(), 3, false);
        assert_eq!(week_plan(&states[3..4], 10.0), None);
    }
}
