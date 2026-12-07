//! The skill tree of a stack goal: the user's skills that carry over or that the plan builds on,
//! then Tier 1, Tier 2 and the capstone.

use std::collections::{HashMap, HashSet};

use super::links::{FedStep, Lineage, PlanIds, feeds_of};
use super::{EdgeKind, SkillTree, TreeEdge, needs};
use crate::domain::SkillId;
use crate::domain::stack_plan::StackPlan;
use crate::domain::stack_plan::states::StepState;

mod left;
mod steps;

use left::Left;
use steps::{step_nodes, tier_count};

/// What the tree is built from.
#[derive(Debug, Clone, Copy)]
pub struct TreeInput<'a> {
    /// The plan as the user sees it.
    pub plan: &'a StackPlan,
    /// Its steps with their states.
    pub states: &'a [StepState],
    /// The path is built.
    pub built: bool,
    /// Profile levels.
    pub levels: &'a HashMap<SkillId, u8>,
    /// The home stack's skills, language first.
    pub home: &'a [SkillId],
    /// Who builds on whom.
    pub lineage: Lineage<'a>,
    /// The 16 `STACK_TIERS` languages.
    pub languages: &'a HashSet<SkillId>,
}

/// The columns before the left side is split.
const COLUMNS: [(&str, &str); 4] = [
    ("stack", "Your stack"),
    ("tier1", "Tier 1 · Foundations"),
    ("tier2", "Tier 2 · Core"),
    ("goal", "Goal"),
];

/// The skills behind `plan_ids` (ids the plan does not know are left out).
fn ids_in(ids: &PlanIds, plan_ids: &[String]) -> Vec<SkillId> {
    plan_ids
        .iter()
        .filter_map(|p| ids.get(p).copied())
        .collect()
}

/// The tree of a stack goal.
#[must_use]
pub fn stack_tree(input: &TreeInput<'_>) -> SkillTree {
    let (plan, states, lineage) = (input.plan, input.states, input.lineage);
    let name = |id: SkillId| {
        lineage
            .graph
            .get(id)
            .map_or_else(String::new, |n| n.name.clone())
    };
    let mut ids: PlanIds = (states.iter().map(|x| (x.step.id.clone(), x.step.skill_id))).collect();
    ids.extend(plan.known.iter().map(|k| (k.id.clone(), k.skill_id)));
    let left = Left::of(input, &name);
    let mut nodes = left.nodes(input, &name);
    nodes.extend(step_nodes(input, &left, &ids));
    let carry = |from, to| TreeEdge {
        from,
        to,
        kind: EdgeKind::CarriesOver,
    };
    let mut edges: Vec<TreeEdge> = (plan.skills.iter())
        .filter_map(|s| s.home_id.map(|h| carry(h, s.skill_id)))
        .collect();
    edges.extend(
        (left.lang.into_iter()).flat_map(|l| left.roots.iter().map(move |to| carry(l, *to))),
    );
    edges.extend(states.iter().flat_map(|x| {
        ids_in(&ids, &x.step.needs)
            .into_iter()
            .map(|n| needs(n, x.step.skill_id))
    }));
    let on_left: HashSet<SkillId> = nodes
        .iter()
        .filter(|n| n.column == 0)
        .map(|n| n.id)
        .collect();
    let known_links: Vec<TreeEdge> = (left.known.iter())
        .flat_map(|k| {
            ids_in(&ids, &k.needs)
                .into_iter()
                .map(|n| needs(n, k.skill_id))
        })
        .collect();
    let fed: Vec<FedStep> = (states.iter())
        .map(|x| FedStep {
            id: x.step.skill_id,
            tier: x.step.tier,
            has_needs: !x.step.needs.is_empty(),
            known_needs: (x.step.skill.as_ref())
                .map_or_else(Vec::new, |s| ids_in(&ids, &s.known_needs)),
        })
        .collect();
    let feeds = feeds_of(&lineage, &fed, &on_left, &known_links, &edges);
    let rows = left
        .len()
        .max(tier_count(states, 1))
        .max(tier_count(states, 2));
    let columns = (COLUMNS.iter())
        .map(|(id, title)| ((*id).to_owned(), (*title).to_owned()))
        .collect();
    SkillTree {
        columns,
        rows,
        nodes,
        edges,
    }
    .with_edges(&feeds)
    .with_home_columns(&lineage, input.languages)
}
