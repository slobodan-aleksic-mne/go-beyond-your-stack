//! A plan as one profile sees it: carry-over only from skills the user has (without Django
//! nothing carries over from it), and skills already held leave the plan. The head start
//! shrinks or grows with both.

use std::collections::HashSet;
use std::hash::BuildHasher;

use super::{PlanSkill, StackPlan};
use crate::domain::SkillId;

/// Percent, rounded half up as the client shows it.
fn percent(part: f64, whole: f64) -> u8 {
    if whole <= 0.0 {
        return 0;
    }
    // Both are small sums of hours; the share is 0–100.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let share = (part * 100.0 / whole).round().min(100.0) as u8;
    share
}

/// The share of the plan's hours `have` covers, and the skills left.
fn without_owned<S: BuildHasher>(
    skills: &[PlanSkill],
    have: &HashSet<SkillId, S>,
) -> (u8, Vec<PlanSkill>) {
    let hours = |list: &mut dyn Iterator<Item = &PlanSkill>| list.map(|s| f64::from(s.hours)).sum();
    let total: f64 = hours(&mut skills.iter());
    let held: f64 = hours(&mut skills.iter().filter(|s| have.contains(&s.skill_id)));
    let left = skills
        .iter()
        .filter(|s| !have.contains(&s.skill_id))
        .cloned()
        .collect();
    (percent(held, total), left)
}

/// The head start a profile holding `have` gets on `plan`: a graph plan by the hours its
/// skills cover; a hand-written one by the carry-over it keeps, plus the hours of plan skills
/// already held.
#[must_use]
pub fn head_start<S: BuildHasher>(plan: &StackPlan, have: &HashSet<SkillId, S>) -> u8 {
    let (owned, left) = without_owned(&plan.skills, have);
    if plan.from_graph {
        return owned;
    }
    let holds = |s: &PlanSkill| s.home_id.is_some_and(|h| have.contains(&h));
    let carries = plan.skills.iter().filter(|s| s.carry.is_some()).count();
    // Carry-over only from a home skill the user has; one with no home skill behind it (pip →
    // go mod) needs at least one home skill held.
    let any_home = plan.skills.iter().any(holds);
    let kept = plan
        .skills
        .iter()
        .filter(|s| s.carry.is_some() && (holds(s) || (s.home_id.is_none() && any_home)))
        .count();
    #[allow(clippy::cast_precision_loss)]
    let carry = percent(
        f64::from(plan.head_start) * kept as f64,
        100.0 * carries as f64,
    );
    if left.len() == plan.skills.len() {
        carry
    } else {
        carry.saturating_add(owned).min(100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::tests::{plan, skill};
    use crate::domain::stack_plan::{Carry, plan_skill_id};

    fn carried(id: &str, home: Option<SkillId>) -> PlanSkill {
        let mut s = skill(id, &[]);
        s.home_id = home;
        s.carry = Some(Carry {
            from: "Django".into(),
            to: id.into(),
            text: String::new(),
        });
        s
    }

    #[test]
    fn carry_over_needs_the_home_skill() {
        let django = plan_skill_id("test", "django");
        let p = plan(vec![
            carried("a", Some(django)),
            carried("b", None),
            skill("c", &[]),
        ]);
        assert_eq!(head_start(&p, &HashSet::from([django])), 40);
        assert_eq!(head_start(&p, &HashSet::new()), 0);
        let held = HashSet::from([django, p.skills[2].skill_id]);
        assert_eq!(head_start(&p, &held), 73, "40 + a third of the hours");
        let none = plan(vec![skill("x", &[])]);
        assert_eq!(head_start(&none, &HashSet::new()), 0);
    }

    #[test]
    fn a_graph_plan_counts_the_hours_held() {
        let mut p = plan(vec![
            skill("a", &[]),
            skill("b", &[]),
            skill("c", &[]),
            skill("d", &[]),
        ]);
        p.from_graph = true;
        p.skills[0].hours = 10;
        let have = HashSet::from([p.skills[0].skill_id]);
        assert_eq!(head_start(&p, &have), 29, "10 of 34 hours");
        p.skills.clear();
        assert_eq!(head_start(&p, &have), 0);
    }
}
