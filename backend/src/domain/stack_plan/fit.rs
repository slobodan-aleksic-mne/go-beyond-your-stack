//! A plan as one profile sees it: carry-over only from skills the user has (without Django
//! nothing carries over from it), and skills already held leave the plan (what needed them
//! moves up). The head start shrinks or grows with both.

use std::collections::HashSet;

use super::owned::{with_known, without_owned};
use super::why::order_why;
use super::{PlanSkill, StackPlan};
use crate::domain::{SkillId, percent};

/// The skills the user has, by id.
pub type Have = HashSet<SkillId>;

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

/// `skill` with its neutral note and no code from a home skill.
fn neutral(skill: &PlanSkill) -> PlanSkill {
    PlanSkill {
        code: None,
        transfer: skill.template.clone(),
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
            Some(home) if !have.contains(&home) => neutral(&without_carry(s, &plan.skills)),
            _ => s.clone(),
        })
        .collect();
    let kept = skills.iter().filter(|s| s.carry.is_some()).count();
    let head_start = percent(usize::from(plan.head_start) * kept, 100 * carries);
    StackPlan {
        head_start,
        skills,
        ..plan.clone()
    }
}

/// A step with no home skill of its own still speaks the plan's home stack ("pip → go mod", a
/// Celery example): it needs some home skill held, else it keeps only the neutral note. With
/// nothing left to carry over there is no head start.
#[must_use]
pub fn with_profile(plan: &StackPlan, have: &Have) -> StackPlan {
    let homes: HashSet<SkillId> = plan.skills.iter().filter_map(|s| s.home_id).collect();
    let any_held = homes.iter().any(|h| have.contains(h));
    let skills: Vec<PlanSkill> = plan
        .skills
        .iter()
        .map(|s| match s.home_id {
            Some(home) if have.contains(&home) => s.clone(),
            None if any_held => s.clone(),
            None if s.carry.is_none() => neutral(s),
            _ => neutral(&without_carry(s, &plan.skills)),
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
    use crate::domain::stack_plan::tests::{plan, skill};
    use crate::domain::stack_plan::{Carry, CodePair, CodeSample};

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

    #[test]
    fn notes_about_the_home_stack_need_some_of_it_held() {
        let sample = |label: &str| CodeSample {
            label: label.into(),
            code: String::new(),
        };
        let otp = PlanSkill {
            transfer: "Like a Celery worker".into(),
            template: "A process".into(),
            code: Some(CodePair {
                from: sample("Celery"),
                to: sample("GenServer"),
            }),
            ..skill("otp", &[])
        };
        let base = plan(vec![carried("orm", Some("Django")), otp.clone()]);
        let java = &with_profile(&base, &Have::new()).skills[1];
        assert_eq!((java.transfer.as_str(), &java.code), ("A process", &None));
        let django = with_profile(&base, &Have::from([home("Django")]));
        assert_eq!(django.skills[1], otp);
    }
}
