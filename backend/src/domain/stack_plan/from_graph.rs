//! A goal with no hand-written plan ("Python / Django", "Ruby") gets one from the skill graph:
//! the language and its tooling, each framework of the chain in order, a test step and a
//! capstone. No carry-over notes or resources: those are never invented.

use super::graph_step::{GRAPH, capstone, step};
use super::{PlanBadge, PlanExtra, StackPlan, plan_skill_id};
use crate::domain::SkillId;
use crate::domain::graph::{Category, SkillGraph};
use crate::domain::stack_catalog::{StackChain, chain_children};
use crate::domain::stack_plan::why::order_why;

/// The plan for `chain`, keyed `key` ("g-python-django").
#[must_use]
pub fn graph_plan(graph: &SkillGraph, chain: &StackChain) -> StackPlan {
    let lang = chain.names[0].clone();
    let (root, last) = (chain.ids[0], chain.ids[chain.ids.len() - 1]);
    let mut first = step(&lang, root, &lang, Category::Language);
    (first.tier, first.hours) = (1, 10);
    first.new_concept = Some(format!(
        "New for you: {lang} itself; everything else builds on it."
    ));
    let tooling_name = format!("{lang} packages & tooling");
    let tooling_id = plan_skill_id(GRAPH, &format!("{lang}-tooling"));
    let mut tooling = step("tooling", tooling_id, &tooling_name, Category::Tooling);
    (tooling.tier, tooling.hours, tooling.needs) = (1, 4, vec![lang.clone()]);
    let mut skills = vec![first, tooling];
    for (i, (&id, name)) in chain.ids.iter().zip(&chain.names).enumerate().skip(1) {
        let mut framework = step(name, id, name, graph.category(id));
        let before = if i == 1 {
            "tooling"
        } else {
            &chain.names[i - 1]
        };
        framework.needs = vec![before.to_owned()];
        skills.push(framework);
    }
    let near: Vec<SkillId> = [chain_children(graph, last), chain_children(graph, root)].concat();
    if graph.category(last) != Category::Testing {
        let tool = near
            .iter()
            .copied()
            .find(|&id| graph.category(id) == Category::Testing && !chain.ids.contains(&id));
        let named = tool
            .and_then(|id| graph.get(id))
            .map(|n| (n.id, n.name.clone()));
        let (id, name) = named.unwrap_or_else(|| {
            (
                plan_skill_id(GRAPH, &format!("{lang}-testing")),
                format!("Testing in {lang}"),
            )
        });
        let mut testing = step(&name, id, &name, Category::Testing);
        (testing.hours, testing.needs) = (4, vec![skills[skills.len() - 1].id.clone()]);
        skills.push(testing);
    }
    let whys: Vec<String> = skills.iter().map(|s| order_why(s, &skills)).collect();
    for (skill, why) in skills.iter_mut().zip(whys) {
        skill.why = why;
    }
    let target = chain.names[chain.names.len() - 1].clone();
    let extras = near
        .into_iter()
        .filter(|id| !skills.iter().any(|s| s.skill_id == *id))
        .filter_map(|id| graph.get(id))
        .fold(Vec::<PlanExtra>::new(), |mut extras, node| {
            if extras.len() < 4 && !extras.iter().any(|e| e.skill_id == node.id) {
                extras.push(PlanExtra {
                    id: node.name.clone(),
                    name: node.name.clone(),
                    hours: 4,
                    resource: None,
                    skill: None,
                    skill_id: node.id,
                });
            }
            extras
        });
    StackPlan {
        title: chain.label.clone(),
        target: target.clone(),
        tier: "medium".into(),
        head_start: 0,
        badge_new: PlanBadge {
            id: "first".into(),
            title: "First steps".into(),
            description: format!("Finish {lang}"),
        },
        capstone: capstone(chain, &lang, &target),
        skills,
        extras,
        from_graph: true,
        known: Vec::new(),
    }
}
