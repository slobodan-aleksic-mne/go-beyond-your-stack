//! A role goal's plan: the stack's plan plus the skills of the role (`seed/role_skills.json`),
//! so a backend and a frontend engineer on one stack learn different things. Each role skill
//! is placed by the skill graph like one the user adds, its missing parents first (never a
//! group: "DevOps" is only a category).

use std::collections::HashMap;

use super::added::place;
use super::edits::AddedSkill;
use super::fit::{Have, percent};
use super::graph_step::step;
use super::{Exercise, PlanSkill, Resource, StackPlan};
use crate::domain::SkillId;
use crate::domain::graph::SkillGraph;

/// A skill a role needs on top of its stack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleSkill {
    /// The graph skill.
    pub skill_id: SkillId,
    /// Why the role needs it.
    pub reason: String,
    /// Study hours.
    pub hours: u16,
    /// Its exercise.
    pub exercise: Exercise,
    /// One curated link.
    pub resource: Resource,
}

/// The study hours of every skill in `plan`.
fn hours(plan: &StackPlan) -> f64 {
    plan.skills.iter().map(|s| f64::from(s.hours)).sum()
}

/// `skill` as a step of `plan`, placed by the graph, with generic notes.
fn placed(plan: &StackPlan, graph: &SkillGraph, skill: SkillId, name: &str) -> PlanSkill {
    let in_plan = (plan.skills.iter())
        .map(|s| (s.skill_id, s.id.clone()))
        .collect();
    let basics: Vec<String> = (plan.skills.iter())
        .filter(|s| s.tier == 1)
        .take(1)
        .map(|s| s.id.clone())
        .collect();
    let added = AddedSkill {
        skill_id: skill,
        name: name.to_owned(),
        after_capstone: false,
        reason: None,
        custom: None,
    };
    let (tier, needs) = place(graph, &added, &in_plan, &Have::new(), &basics);
    PlanSkill {
        tier,
        needs,
        ..step(&skill.0.to_string(), skill, name, graph.category(skill))
    }
}

/// The skills of `role` this user's goal needs: not one that a skill they have builds on
/// (`PostgreSQL` covers SQL). A step they finished always stays, and a finished goal keeps
/// exactly those, so a later change to the profile or the seed never reopens it.
#[must_use]
#[allow(
    clippy::implicit_hasher,
    reason = "the journey holds the reached levels in a plain map"
)]
pub fn needed(
    role: &[RoleSkill],
    graph: &SkillGraph,
    have: &Have,
    reached: &HashMap<SkillId, u8>,
    finished: bool,
) -> Vec<RoleSkill> {
    (role.iter())
        .filter(|r| {
            reached.contains_key(&r.skill_id) || !finished && !graph.is_covered(r.skill_id, have)
        })
        .cloned()
        .collect()
}

/// `base` with the skills of `role` it lacks; the ones in `have` leave the plan later, like any
/// other. The stack's head start counts for its share of the hours.
#[must_use]
pub fn with_role(
    base: &StackPlan,
    role: &[RoleSkill],
    graph: &SkillGraph,
    have: &Have,
) -> StackPlan {
    let mut plan = base.clone();
    for wanted in role {
        let in_plan: Have = plan.skills.iter().map(|s| s.skill_id).collect();
        if in_plan.contains(&wanted.skill_id) {
            continue;
        }
        let name = |id: SkillId| graph.get(id).map_or_else(String::new, |n| n.name.clone());
        for parent in graph.parents_to_learn(wanted.skill_id, &in_plan, have) {
            let mut parent = placed(&plan, graph, parent, &name(parent));
            parent.why = format!("{} builds on it.", name(wanted.skill_id));
            plan.skills.push(parent);
        }
        let mut skill = placed(&plan, graph, wanted.skill_id, &name(wanted.skill_id));
        skill.why.clone_from(&wanted.reason);
        skill.hours = wanted.hours;
        skill.exercise.clone_from(&wanted.exercise);
        skill.resources = vec![wanted.resource.clone()];
        plan.skills.push(skill);
    }
    // A skill that is a step already can't be offered to add.
    let steps: Have = plan.skills.iter().map(|s| s.skill_id).collect();
    plan.extras.retain(|x| !steps.contains(&x.skill_id));
    plan.head_start = percent(
        f64::from(base.head_start) * hours(base),
        100.0 * hours(&plan),
    );
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::graph::lookup::tests::graph;
    use crate::domain::stack_plan::PlanExtra;
    use crate::domain::stack_plan::tests::{plan, skill};

    fn role_skill(skill_id: SkillId) -> RoleSkill {
        RoleSkill {
            skill_id,
            reason: "The role needs it.".into(),
            hours: 8,
            exercise: Exercise {
                prompt: "Do it.".into(),
                items: vec!["Done".into()],
            },
            resource: Resource {
                kind: "docs".into(),
                title: "Docs".into(),
                url: "https://example.com".into(),
            },
        }
    }

    /// A one-step plan (tier 1) with `wanted` added for a user who has `have`.
    fn added(wanted: &[&str], have: &[&str]) -> Vec<(String, u8, Vec<String>)> {
        let (g, id) = graph();
        let mut basics = skill("basics", &[]);
        basics.tier = 1;
        let role: Vec<_> = wanted.iter().map(|n| role_skill(id(n))).collect();
        let have: Have = have.iter().map(|n| id(n)).collect();
        let role = needed(&role, &g, &have, &HashMap::new(), false);
        let plan = with_role(&plan(vec![basics]), &role, &g, &have);
        let names = |needs: &[String]| {
            let named = |n: &String| plan.skills.iter().find(|s| s.id == *n).unwrap();
            needs.iter().map(|n| named(n).name.clone()).collect()
        };
        (plan.skills.iter().skip(1))
            .map(|s| (s.name.clone(), s.tier, names(&s.needs)))
            .collect()
    }

    #[test]
    fn parents_come_first_and_a_group_is_never_a_step() {
        assert_eq!(
            added(&["Express", "Terraform"], &[]),
            [
                ("JavaScript".into(), 1, vec![]),
                ("Node.js".into(), 2, vec!["JavaScript".into()]),
                ("Express".into(), 2, vec!["Node.js".into()]),
                ("Terraform".into(), 2, vec!["basics".into()]),
            ]
        );
    }

    #[test]
    fn a_skill_in_the_plan_or_covered_by_one_the_user_has_is_not_added() {
        assert_eq!(added(&["SQL"], &["PostgreSQL"]), []);
        assert_eq!(added(&["Git", "Git"], &[]).len(), 1);
        let express: Vec<_> = added(&["Express"], &["Angular"]);
        assert_eq!(express.len(), 2, "Angular covers JavaScript, not Node.js");
    }

    #[test]
    fn a_finished_step_stays_and_a_finished_goal_gets_no_new_one() {
        let (g, id) = graph();
        let role = [role_skill(id("SQL")), role_skill(id("Git"))];
        let have = Have::from([id("PostgreSQL")]);
        let reached = HashMap::from([(id("SQL"), 3)]);
        assert_eq!(needed(&role, &g, &have, &reached, false), role);
        assert_eq!(needed(&role, &g, &have, &reached, true), role[..1]);
    }

    #[test]
    fn the_step_keeps_the_roles_notes_and_the_head_start_counts_for_its_share() {
        let (g, id) = graph();
        let mut base = plan(vec![skill("a", &[])]);
        base.extras = vec![PlanExtra {
            id: "git".into(),
            name: "Git".into(),
            hours: 2,
            resource: None,
            skill: None,
            skill_id: id("Git"),
        }];
        let fitted = with_role(&base, &[role_skill(id("Git"))], &g, &Have::new());
        let git = &fitted.skills[1];
        assert_eq!((git.why.as_str(), git.hours), ("The role needs it.", 8));
        assert_eq!((git.exercise.items.len(), git.resources.len()), (1, 1));
        assert_eq!(fitted.extras, [], "a step is not offered to add");
        // 40% of 8 hours is 20% of 16.
        assert_eq!((base.head_start, fitted.head_start), (40, 20));
        assert_eq!(with_role(&base, &[], &g, &Have::new()), base);
    }
}
