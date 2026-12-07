//! Plan skills the user already has leave the plan (never learn twice): what needed them keeps
//! them as known needs, and their hours become the head start.

use std::collections::HashSet;

use super::fit::{Have, percent};
use super::{KnownSkill, PlanSkill, StackPlan};

/// Skills the user has leave the plan; the head start is the share of hours they cover.
#[must_use]
pub fn without_owned(plan: &StackPlan, have: &Have) -> StackPlan {
    let hours = |s: &&PlanSkill| f64::from(s.hours);
    let total: f64 = plan.skills.iter().map(|s| hours(&s)).sum();
    let owned: Vec<&PlanSkill> = plan
        .skills
        .iter()
        .filter(|s| have.contains(&s.skill_id))
        .collect();
    let held: f64 = owned.iter().map(hours).sum();
    let gone: HashSet<&str> = owned.iter().map(|s| s.id.as_str()).collect();
    let skills = plan
        .skills
        .iter()
        .filter(|s| !gone.contains(s.id.as_str()))
        .map(|s| {
            let (left, known): (Vec<String>, Vec<String>) = s
                .needs
                .iter()
                .cloned()
                .partition(|n| !gone.contains(n.as_str()));
            PlanSkill {
                needs: left,
                known_needs: [s.known_needs.clone(), known].concat(),
                ..s.clone()
            }
        })
        .collect();
    let known = owned.iter().map(|s| KnownSkill {
        id: s.id.clone(),
        skill_id: s.skill_id,
        name: s.short.clone(),
        needs: s
            .needs
            .iter()
            .filter(|n| gone.contains(n.as_str()))
            .cloned()
            .collect(),
    });
    StackPlan {
        skills,
        known: plan.known.iter().cloned().chain(known).collect(),
        head_start: percent(held, total),
        ..plan.clone()
    }
}

/// Plan skills already known leave a hand-written plan too; their hours add to the head start.
#[must_use]
pub fn with_known(plan: &StackPlan, have: &Have) -> StackPlan {
    let fitted = without_owned(plan, have);
    if fitted.skills.len() == plan.skills.len() {
        return plan.clone();
    }
    let head_start = plan.head_start.saturating_add(fitted.head_start).min(100);
    StackPlan {
        head_start,
        ..fitted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::fit::{fit, head_start};
    use crate::domain::stack_plan::tests::{plan, skill};

    #[test]
    fn owned_skills_leave_and_what_needed_them_keeps_it_as_known() {
        let base = plan(vec![
            skill("a", &[]),
            skill("b", &["a"]),
            skill("c", &["b"]),
        ]);
        let have = Have::from([base.skills[0].skill_id]);
        let fitted = without_owned(&base, &have);
        let ids: Vec<_> = fitted.skills.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["b", "c"]);
        assert_eq!(
            (
                fitted.skills[0].needs.len(),
                fitted.skills[0].known_needs.clone()
            ),
            (0, vec!["a".to_owned()])
        );
        assert_eq!(fitted.known[0].name, "a");
        let both = Have::from([base.skills[0].skill_id, base.skills[1].skill_id]);
        assert_eq!(without_owned(&base, &both).known[1].needs, ["a"]);
        assert_eq!(fitted.head_start, 33, "8 of 24 hours");
        assert_eq!(without_owned(&plan(Vec::new()), &have).head_start, 0);
    }

    #[test]
    fn known_plan_skills_add_to_a_hand_written_head_start() {
        let base = plan(vec![skill("a", &[]), skill("b", &[])]);
        assert_eq!(with_known(&base, &Have::new()), base);
        let have = Have::from([base.skills[0].skill_id]);
        let fitted = with_known(&base, &have);
        assert_eq!((fitted.head_start, fitted.skills.len()), (90, 1));
        assert_eq!(fit(&base, &have).skills.len(), 1);
        let graph = StackPlan {
            from_graph: true,
            ..base.clone()
        };
        assert_eq!(head_start(&graph, &have), 50);
        assert_eq!(percent(3.0, 2.0), 100);
    }
}
