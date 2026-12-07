//! A plan as one profile sees it: carry-over only from skills the user has (without Django
//! nothing carries over from it), and skills already held leave the plan (what needed them
//! moves up). The head start shrinks or grows with both.

use std::collections::HashSet;

use super::owned::{with_known, without_owned};
use super::why::order_why;
use super::{PlanSkill, StackPlan};
use crate::domain::SkillId;

/// The skills the user has, by id.
pub type Have = HashSet<SkillId>;

/// Percent of `part` in `whole`, rounded, at most 100.
pub(crate) fn percent(part: f64, whole: f64) -> u8 {
    if whole <= 0.0 {
        return 0;
    }
    // A share of hours or steps: 0–100.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let share = (part * 100.0 / whole).round().min(100.0) as u8;
    share
}

/// `skill` with nothing carried over.
fn without_carry(skill: &PlanSkill, all: &[PlanSkill]) -> PlanSkill {
    PlanSkill {
        home: None,
        home_id: None,
        carry: None,
        base: 0,
        why: order_why(skill, all),
        ..skill.clone()
    }
}

/// Carry-over only from home skills the user has; the head start keeps the share kept.
#[must_use]
pub fn for_user(plan: &StackPlan, have: &Have) -> StackPlan {
    let carries = plan.skills.iter().filter(|s| s.carry.is_some()).count();
    let skills: Vec<PlanSkill> = plan
        .skills
        .iter()
        .map(|s| match s.home_id {
            Some(home) if !have.contains(&home) => PlanSkill {
                code: None,
                transfer: s.template.clone(),
                ..without_carry(s, &plan.skills)
            },
            _ => s.clone(),
        })
        .collect();
    let kept = skills.iter().filter(|s| s.carry.is_some()).count();
    #[allow(clippy::cast_precision_loss)]
    let head_start = percent(
        f64::from(plan.head_start) * kept as f64,
        100.0 * carries as f64,
    );
    StackPlan {
        head_start,
        skills,
        ..plan.clone()
    }
}

/// A carry-over with no home skill behind it ("pip → go mod") needs some home skill held;
/// with nothing left to carry over there is no head start.
#[must_use]
pub fn with_profile(plan: &StackPlan, have: &Have) -> StackPlan {
    let homes: HashSet<SkillId> = plan.skills.iter().filter_map(|s| s.home_id).collect();
    let any_held = homes.iter().any(|h| have.contains(h));
    let skills: Vec<PlanSkill> = plan
        .skills
        .iter()
        .map(|s| match s.home_id {
            Some(home) if have.contains(&home) => s.clone(),
            None if any_held || s.carry.is_none() => s.clone(),
            _ => without_carry(s, &plan.skills),
        })
        .collect();
    let head_start = if skills.iter().any(|s| s.carry.is_some()) {
        plan.head_start
    } else {
        0
    };
    StackPlan {
        head_start,
        skills,
        ..plan.clone()
    }
}

/// The plan as this profile sees it.
#[must_use]
pub fn fit(plan: &StackPlan, have: &Have) -> StackPlan {
    if plan.from_graph {
        return without_owned(plan, have);
    }
    with_known(&with_profile(&for_user(plan, have), have), have)
}

/// The head start a profile holding `have` gets on `plan`: what the gap shows too.
#[must_use]
pub fn head_start(plan: &StackPlan, have: &Have) -> u8 {
    fit(plan, have).head_start
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::Carry;
    use crate::domain::stack_plan::tests::{plan, skill};

    /// A home skill id.
    fn home(name: &str) -> SkillId {
        crate::domain::stack_plan::plan_skill_id("home", name)
    }

    /// `id` carrying over from home skill `from` (none: a carry with no home skill behind it).
    fn carried(id: &str, from: Option<&str>) -> PlanSkill {
        PlanSkill {
            home: from.map(Into::into),
            home_id: from.map(home),
            carry: Some(Carry {
                from: from.unwrap_or("pip").into(),
                to: id.into(),
                text: "Same idea".into(),
            }),
            base: 2,
            ..skill(id, &[])
        }
    }

    #[test]
    fn only_home_skills_the_user_has_carry_over() {
        let base = plan(vec![
            carried("orm", Some("Django")),
            carried("views", Some("Flask")),
            skill("x", &[]),
        ]);
        let have = Have::from([home("Django")]);
        let mine = for_user(&base, &have);
        assert_eq!(
            mine.head_start, 20,
            "one of two carry-overs kept: half of 40"
        );
        assert!(mine.skills[0].carry.is_some());
        let lost = &mine.skills[1];
        assert_eq!(
            (lost.carry.is_none(), lost.base, lost.code.is_none()),
            (true, 0, true)
        );
        assert_eq!(lost.transfer, lost.template);
        assert_eq!(for_user(&plan(vec![skill("x", &[])]), &have).head_start, 0);
    }

    #[test]
    fn a_carry_with_no_home_skill_needs_some_home_skill_held() {
        let base = plan(vec![
            carried("orm", Some("Django")),
            carried("modules", None),
        ]);
        let none = with_profile(&base, &Have::new());
        assert!(none.skills.iter().all(|s| s.carry.is_none()));
        assert_eq!(none.head_start, 0);
        let held = with_profile(&base, &Have::from([home("Django")]));
        assert!(held.skills.iter().all(|s| s.carry.is_some()));
        assert_eq!(held.head_start, 40);
    }
}
