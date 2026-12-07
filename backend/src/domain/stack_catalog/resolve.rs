//! Turns the seed's names into stored skills: graph rows, stack skills (Rust, Axum) and plan
//! skills (a plan step or capstone the graph lacks), each with a stable UUID v5.

use std::collections::HashSet;

use super::{CatalogError, StackSkillRow, unknown};
use crate::domain::graph::{Category, Graph, GraphNode, SkillGraph};
use crate::domain::stack_plan::language::{LanguageGoal, language_plan};
use crate::domain::stack_plan::{StackPlan, plan_skill_id};
use crate::domain::{SkillId, SkillKind, SkillSource};

/// The graph rows as stored skills.
pub(super) fn graph_nodes(graph: &Graph) -> Vec<GraphNode> {
    graph
        .skills
        .iter()
        .map(|s| GraphNode {
            id: s.id,
            name: s.name.clone(),
            kind: s.kind,
            parent: s.parent_id,
            source: SkillSource::Graph,
        })
        .collect()
}

/// The id of a stack skill ("Rust").
#[must_use]
pub fn stack_skill_id(name: &str) -> SkillId {
    plan_skill_id("stack", name)
}

/// Adds the stack skills, each under its parent by name.
pub(super) fn stack_nodes(
    nodes: &mut Vec<GraphNode>,
    rows: &[StackSkillRow],
) -> Result<(), CatalogError> {
    for row in rows {
        let parent = match &row.parent {
            Some(name) => Some(
                SkillGraph::new(nodes.clone())
                    .named(name)
                    .map(|n| n.id)
                    .ok_or_else(|| unknown(name))?,
            ),
            None => None,
        };
        nodes.push(GraphNode {
            id: stack_skill_id(&row.name),
            name: row.name.clone(),
            kind: row.kind,
            parent,
            source: SkillSource::Stack,
        });
    }
    Ok(())
}

/// Adds a plan skill unless one with its id is stored already.
fn push(nodes: &mut Vec<GraphNode>, id: SkillId, name: &str, category: Category) {
    if !nodes.iter().any(|n| n.id == id) {
        nodes.push(GraphNode {
            id,
            name: name.to_owned(),
            kind: SkillKind::Skill,
            parent: None,
            source: SkillSource::Plan(category),
        });
    }
}

/// Stores the plan skills of a built plan (its steps, extras and capstone the graph lacks).
pub(super) fn push_plan_nodes(nodes: &mut Vec<GraphNode>, plan: &StackPlan) {
    for skill in &plan.skills {
        push(
            nodes,
            skill.skill_id,
            &skill.name,
            Category::from_plan(&skill.category),
        );
    }
    for extra in &plan.extras {
        push(nodes, extra.skill_id, &extra.name, Category::Tooling);
    }
    push(
        nodes,
        plan.capstone.skill_id,
        &plan.capstone.name,
        Category::Concept,
    );
}

/// A hand-written plan with every skill resolved: named ones to their stored skill, the rest
/// to plan skills keyed by the plan.
pub(super) fn hand_plan(
    nodes: &mut Vec<GraphNode>,
    graph: &SkillGraph,
    key: &str,
    mut plan: StackPlan,
) -> Result<StackPlan, CatalogError> {
    let stored = |name: &Option<String>, id: &str| match name {
        Some(name) => graph.named(name).map(|n| n.id).ok_or_else(|| unknown(name)),
        None => Ok(plan_skill_id(key, id)),
    };
    for skill in &mut plan.skills {
        skill.skill_id = stored(&skill.skill, &skill.id)?;
        skill.home_id = match &skill.home {
            Some(home) => Some(graph.named(home).ok_or_else(|| unknown(home))?.id),
            None => None,
        };
    }
    for extra in &mut plan.extras {
        extra.skill_id = stored(&extra.skill, &extra.id)?;
    }
    plan.capstone.skill_id = plan_skill_id(key, &plan.capstone.id);
    push_plan_nodes(nodes, &plan);
    Ok(plan)
}

/// The language-only plan of a resolved stack plan, with its own capstone.
pub(super) fn language(
    nodes: &mut Vec<GraphNode>,
    key: &str,
    plan: &StackPlan,
    goal: &LanguageGoal,
) -> StackPlan {
    let mut lang = language_plan(plan, goal);
    lang.capstone.skill_id = plan_skill_id(key, &lang.capstone.id);
    push_plan_nodes(nodes, &lang);
    lang
}

/// Two stored skills with one name (ignoring case) would break the unique index.
pub(super) fn unique_names(nodes: &[GraphNode]) -> Result<(), CatalogError> {
    let mut seen = HashSet::new();
    match nodes.iter().find(|n| !seen.insert(n.name.to_lowercase())) {
        Some(twice) => Err(CatalogError(format!("two skills named {}", twice.name))),
        None => Ok(()),
    }
}
