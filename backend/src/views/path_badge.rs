//! A path's badges, derived from the steps done (never stored): "Bridge builder" for skills
//! that carry over from the home stack, the plan's badge for its one new idea, and the boss
//! badge for the capstone. A badge the path cannot give is left out.

use crate::domain::stack_plan::steps::Step;
use crate::domain::stack_plan::{StackPlan, Trail};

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

/// The badge `(id, title, description)` earned once `count` of the finished steps reaches `need`.
fn badge(
    (id, title, description): (&str, &str, &str),
    trail: &Trail,
    need: usize,
    count: impl Fn(&[Step]) -> usize,
) -> Badge {
    let got = count(trail.finished()).min(need);
    // Before the last finished step.
    let before = trail.finished().split_last();
    let had = before.is_some_and(|(_, steps)| count(steps) >= need);
    Badge {
        id: id.to_owned(),
        title: title.to_owned(),
        description: description.to_owned(),
        progress: format!("{got}/{need}"),
        earned: got >= need,
        is_new: got >= need && !had,
    }
}

/// The badges of `plan` after the finished steps of its `trail`.
#[must_use]
pub fn badges(plan: &StackPlan, trail: &Trail) -> Vec<Badge> {
    let mut badges = Vec::new();
    let bridged = |steps: &[Step]| {
        (steps.iter())
            .filter(|s| s.skill.as_ref().is_some_and(|k| k.carry.is_some()))
            .count()
    };
    let carries = bridged(trail.all()).min(3);
    if carries > 0 {
        let skills = if carries == 1 {
            "skill that carries"
        } else {
            "skills that carry"
        };
        let how = format!("Finish {carries} {skills} over from your stack");
        let text = ("bridge", "Bridge builder", how.as_str());
        badges.push(badge(text, trail, carries, bridged));
    }
    if let Some(new) = plan.skills.iter().find(|s| s.new_concept.is_some()) {
        let b = &plan.badge_new;
        let text = (b.id.as_str(), b.title.as_str(), b.description.as_str());
        let learned = |steps: &[Step]| usize::from(steps.iter().any(|s| s.id == new.id));
        badges.push(badge(text, trail, 1, learned));
    }
    // Named after its capstone, so two finished paths' boss badges tell apart.
    let boss = format!("Boss: {}", plan.capstone.name);
    let text = ("boss", boss.as_str(), "Ship the capstone");
    let shipped = |steps: &[Step]| usize::from(steps.len() == trail.all().len());
    badges.push(badge(text, trail, 1, shipped));
    badges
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
        let at = |done| badges(&p, &Trail::new(steps.clone(), done));
        let ids: Vec<String> = at(0).into_iter().map(|b| b.id).collect();
        assert_eq!(ids, ["bridge", "new", "boss"]);
        assert_eq!(
            at(0)[0].description,
            "Finish 3 skills that carry over from your stack"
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
        assert_eq!(badges(&p, &Trail::new(steps_of(&p), 0)).len(), 1);
        p.skills[0].carry = Some(Carry {
            from: "X".into(),
            to: "Y".into(),
            text: String::new(),
        });
        assert_eq!(
            badges(&p, &Trail::new(steps_of(&p), 0))[0].description,
            "Finish 1 skill that carries over from your stack"
        );
    }
}
