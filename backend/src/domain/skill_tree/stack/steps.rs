//! The tree's step nodes: Tier 1, Tier 2 and the capstone, each with its state and caption.

use std::collections::HashSet;

use super::left::Left;
use super::{TreeInput, ids_in};
use crate::domain::skill_tree::links::PlanIds;
use crate::domain::skill_tree::{NodeState, TreeNode};
use crate::domain::stack_plan::states::{StepState, StepStatus};

/// A step's state and caption; `number` counts from 1.
fn step_look(
    x: &StepState,
    built: bool,
    number: usize,
    done: &HashSet<&str>,
) -> (NodeState, String) {
    let step = &x.step;
    let xp = format!("+{} XP", step.xp());
    match x.status {
        _ if step.tier == 3 && x.status == StepStatus::Done => (NodeState::Goal, "Shipped".into()),
        _ if step.tier == 3 => (NodeState::Goal, "Boss · capstone".into()),
        StepStatus::Done => (NodeState::Done, format!("Done · {} XP", step.xp())),
        StepStatus::InProgress | StepStatus::UpNext if built => {
            (NodeState::InProgress, "In progress".into())
        }
        _ if !built && step.skill.as_ref().is_some_and(|s| s.base > 0) => {
            (NodeState::Partly, format!("Partly known · {xp}"))
        }
        _ if !built && step.needs.is_empty() => (NodeState::Ready, format!("Ready · {xp}")),
        // Nothing it needs is open: it only waits its turn, so say that, not "Locked".
        _ if built && step.needs.iter().all(|n| done.contains(n.as_str())) => {
            (NodeState::Locked, format!("Waiting · step {number} · {xp}"))
        }
        _ => (NodeState::Locked, format!("Locked · {xp}")),
    }
}

/// How many steps tier `t` has.
pub fn tier_count(states: &[StepState], t: u8) -> usize {
    states.iter().filter(|x| x.step.tier == t).count()
}

/// The step nodes, in plan order.
pub fn step_nodes(input: &TreeInput<'_>, left: &Left<'_>, ids: &PlanIds) -> Vec<TreeNode> {
    let states = input.states;
    let done: HashSet<&str> = (states.iter())
        .filter(|x| x.status == StepStatus::Done)
        .map(|x| x.step.id.as_str())
        .collect();
    let mut nodes = Vec::new();
    for (i, x) in states.iter().enumerate() {
        let step = &x.step;
        let (state, caption) = step_look(x, input.built, i + 1, &done);
        let row = if step.tier == 3 {
            tier_count(states, 2).saturating_sub(1) / 2
        } else {
            (states.iter().filter(|y| y.step.tier == step.tier))
                .position(|y| y.step.id == step.id)
                .unwrap_or(0)
        };
        let mut needs = ids_in(ids, &step.needs);
        needs.extend(step.skill.as_ref().and_then(|s| s.home_id));
        needs.extend(left.lang.filter(|_| left.roots.contains(&step.skill_id)));
        nodes.push(TreeNode {
            id: step.skill_id,
            name: if step.tier == 3 {
                format!("{} API", input.plan.target)
            } else {
                step.short.clone()
            },
            caption,
            state,
            column: usize::from(step.tier),
            row,
            needs,
            unlocks: (states.iter())
                .filter(|y| y.step.needs.contains(&step.id))
                .map(|y| y.step.skill_id)
                .collect(),
        });
    }
    nodes
}
