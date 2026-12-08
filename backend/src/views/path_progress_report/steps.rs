//! The steps around "now": the current one with its exercise and the next four.

use super::{AfterStep, NextStep};
use crate::domain::skill_checklist_item::items_of;
use crate::domain::stack_plan::StackPlan;
use crate::domain::stack_plan::states::{StepState, StepStatus};

/// The current step; `None` once every step is done.
#[must_use]
pub fn next_step(plan: &StackPlan, states: &[StepState]) -> Option<NextStep> {
    let x = states.iter().find(|x| x.status != StepStatus::Done)?;
    let step = &x.step;
    let needs: Vec<&str> = (step.needs.iter())
        .filter_map(|n| states.iter().find(|y| &y.step.id == n))
        .map(|y| y.step.short.as_str())
        .collect();
    let (meta, why, prompt) = match &step.skill {
        Some(s) => {
            let tier = if s.tier == 1 {
                "Tier 1 · Foundations"
            } else {
                "Tier 2 · Core"
            };
            let xp = step.xp();
            let meta = format!(
                "{tier} · {} h · +{xp} XP · Lv {} → {}",
                s.hours, s.base, s.target
            );
            (meta, s.why.clone(), s.exercise.prompt.clone())
        }
        None => (
            "Capstone · build it end to end".to_owned(),
            plan.capstone.why.clone(),
            plan.capstone.exercise.clone(),
        ),
    };
    let before = if needs.is_empty() {
        String::new()
    } else {
        format!("Its prerequisites ({}) are done. ", needs.join(", "))
    };
    Some(NextStep {
        skill_id: step.skill_id,
        name: step.name.clone(),
        meta,
        pill: if x.status == StepStatus::InProgress {
            "In progress"
        } else {
            "Ready now"
        }
        .into(),
        why: before + &why,
        prompt,
        items: items_of(plan, step).to_vec(),
    })
}

/// The four steps after the current one.
#[must_use]
pub fn after_steps(states: &[StepState]) -> Vec<AfterStep> {
    (states.iter().filter(|x| x.status == StepStatus::Locked))
        .take(4)
        .map(|x| {
            let lock = x.lock_note.clone().unwrap_or_default();
            AfterStep {
                skill_id: x.step.skill_id,
                name: x.step.name.clone(),
                note: if x.step.tier == 3 {
                    format!("Capstone · {}", lock.to_lowercase())
                } else {
                    format!("{lock} · {} h", x.step.hours)
                },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::Trail;
    use crate::domain::stack_plan::states::states_of;
    use crate::domain::stack_plan::steps::steps_of;
    use crate::domain::stack_plan::tests::{plan, skill};

    /// a (tier 1) → b → c, the capstone, then a step after it.
    fn sample() -> StackPlan {
        let mut a = skill("a", &[]);
        a.tier = 1;
        let late = crate::domain::stack_plan::PlanSkill {
            after_capstone: true,
            ..skill("late", &[])
        };
        plan(vec![a, skill("b", &["a"]), late, skill("c", &["b"])])
    }

    #[test]
    fn the_next_step_says_why_it_comes_now_with_its_exercise() {
        let p = sample();
        let at = |done, started| states_of(&Trail::new(steps_of(&p), done), started);
        let first = next_step(&p, &at(0, false)).unwrap();
        assert_eq!(first.meta, "Tier 1 · Foundations · 8 h · +80 XP · Lv 0 → 3");
        assert_eq!((first.pill.as_str(), first.why.as_str()), ("Ready now", ""));
        assert_eq!(first.items.len(), 3);
        let b = next_step(&p, &at(1, true)).unwrap();
        assert!(b.meta.starts_with("Tier 2 · Core"));
        assert_eq!(b.pill, "In progress");
        assert_eq!(b.why, "Its prerequisites (a) are done. ");
        let cap = next_step(&p, &at(3, false)).unwrap();
        assert_eq!(cap.meta, "Capstone · build it end to end");
        assert_eq!(cap.why, "Its prerequisites (b, c) are done. Together");
        assert_eq!((cap.prompt.as_str(), cap.items.len()), ("Ship it", 1));
        assert_eq!(next_step(&p, &at(5, false)), None);
    }

    #[test]
    fn the_four_steps_after_now_say_what_unlocks_them() {
        let at = |done| states_of(&Trail::new(steps_of(&sample()), done), false);
        let after = after_steps(&at(0));
        let notes: Vec<&str> = after.iter().map(|a| a.note.as_str()).collect();
        assert_eq!(
            notes,
            [
                "Unlocks after a · 8 h",
                "Unlocks after b · 8 h",
                "Capstone · unlocks after all tier 2 steps",
                "Waiting · step 5 · 8 h",
            ]
        );
        assert_eq!(after_steps(&at(5)), []);
    }
}
