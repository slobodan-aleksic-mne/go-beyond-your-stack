//! A path's badges, derived from the steps done (never stored): "Bridge builder" for skills
//! that carry over from the home stack, the plan's badge for its one new idea, and the boss
//! badge for the capstone. A badge the path cannot give is left out.

use crate::domain::stack_plan::StackPlan;
use crate::domain::stack_plan::steps::Step;

/// One badge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Badge {
    /// Its id.
    pub id: String,
    /// "Bridge builder".
    pub title: String,
    /// How it is earned.
    pub description: String,
    /// "2/3".
    pub progress: String,
    /// Earned.
    pub earned: bool,
    /// Earned by the last step done.
    pub is_new: bool,
}

/// A badge rule: how much it needs, and how much the first `n` steps give.
struct Rule<'a> {
    id: String,
    title: String,
    description: String,
    need: usize,
    got: Box<dyn Fn(usize) -> usize + 'a>,
}

/// The badges of `plan` with its `steps`, after `done` steps.
#[must_use]
pub fn badges(plan: &StackPlan, steps: &[Step], done: usize) -> Vec<Badge> {
    let bridged = |n: usize| {
        (steps.iter().take(n))
            .filter(|s| s.skill.as_ref().is_some_and(|k| k.carry.is_some()))
            .count()
    };
    let carries = bridged(steps.len()).min(3);
    let new_id = (plan.skills.iter())
        .find(|s| s.new_concept.is_some())
        .map(|s| s.id.clone());
    let mut rules: Vec<Rule<'_>> = Vec::new();
    if carries > 0 {
        let skills = if carries == 1 {
            "skill that carries"
        } else {
            "skills that carry"
        };
        rules.push(Rule {
            id: "bridge".into(),
            title: "Bridge builder".into(),
            description: format!("Finished {carries} {skills} over from your stack"),
            need: carries,
            got: Box::new(move |n| bridged(n).min(carries)),
        });
    }
    if let Some(id) = new_id {
        let b = &plan.badge_new;
        rules.push(Rule {
            id: b.id.clone(),
            title: b.title.clone(),
            description: b.description.clone(),
            need: 1,
            got: Box::new(move |n| usize::from(steps.iter().take(n).any(|s| s.id == id))),
        });
    }
    rules.push(Rule {
        id: "boss".into(),
        // Named after its capstone, so two finished paths' boss badges tell apart.
        title: format!("Boss: {}", plan.capstone.name),
        description: "Ship the capstone".into(),
        need: 1,
        got: Box::new(move |n| usize::from(n >= steps.len())),
    });
    (rules.into_iter())
        .map(|r| {
            let earned = (r.got)(done) >= r.need;
            let before = done > 0 && (r.got)(done - 1) >= r.need;
            Badge {
                progress: format!("{}/{}", (r.got)(done), r.need),
                id: r.id,
                title: r.title,
                description: r.description,
                earned,
                is_new: earned && !before,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::steps::steps_of;
    use crate::domain::stack_plan::tests::{plan, skill};
    use crate::domain::stack_plan::{Carry, PlanSkill};

    /// a carries over and holds the new idea; b and c carry over too.
    fn sample() -> StackPlan {
        let carry = Some(Carry {
            from: "X".into(),
            to: "Y".into(),
            text: String::new(),
        });
        let with = |id: &str, needs: &[&str]| PlanSkill {
            carry: carry.clone(),
            ..skill(id, needs)
        };
        let a = PlanSkill {
            new_concept: Some("BEAM".into()),
            tier: 1,
            ..with("a", &[])
        };
        plan(vec![
            a,
            with("b", &["a"]),
            with("c", &["b"]),
            with("d", &["c"]),
        ])
    }

    #[test]
    fn badges_follow_the_steps_done() {
        let p = sample();
        let steps = steps_of(&p);
        let at = |done| badges(&p, &steps, done);
        let ids: Vec<String> = at(0).into_iter().map(|b| b.id).collect();
        assert_eq!(ids, ["bridge", "new", "boss"]);
        assert_eq!(
            at(0)[0].description,
            "Finished 3 skills that carry over from your stack"
        );
        let one = at(1);
        assert_eq!(
            (one[0].progress.as_str(), one[1].earned, one[1].is_new),
            ("1/3", true, true)
        );
        let three = at(3);
        assert!(three[0].is_new && !three[1].is_new);
        let all = at(steps.len());
        assert_eq!(all[2].title, "Boss: Build it");
        assert!(all[2].is_new && !all[0].is_new);
    }

    #[test]
    fn badges_a_path_cannot_give_are_left_out() {
        let mut p = plan(vec![skill("a", &[])]);
        let steps = steps_of(&p);
        assert_eq!(badges(&p, &steps, 0).len(), 1);
        p.skills[0].carry = Some(Carry {
            from: "X".into(),
            to: "Y".into(),
            text: String::new(),
        });
        let steps = steps_of(&p);
        assert_eq!(
            badges(&p, &steps, 0)[0].description,
            "Finished 1 skill that carries over from your stack"
        );
    }
}
