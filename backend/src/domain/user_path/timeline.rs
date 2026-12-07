//! Path's timeline: the skills the user has that lead to the path (root first, read from the
//! skill tree's own lines), then every step in order and the capstone as the goal.

use std::collections::{HashMap, HashSet};

use crate::domain::SkillId;
use crate::domain::skill_tree::{NodeState, SkillTree, TreeNode};
use crate::domain::stack_plan::StackPlan;
use crate::domain::stack_plan::states::{StepState, StepStatus};

/// How a point is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimelineState {
    /// Known before the path.
    Known,
    /// A finished step.
    Done,
    /// The current step.
    Current,
    /// A later step.
    Locked,
    /// The capstone.
    Goal,
}

/// One point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineItem {
    /// The skill.
    pub id: SkillId,
    /// Its name.
    pub name: String,
    /// "Now · 6 h".
    pub caption: String,
    /// How it is drawn.
    pub state: TimelineState,
    /// "You have", "Tier 1", "Tier 2", "Capstone".
    pub group: String,
    /// Steps open on click.
    pub is_step: bool,
}

/// The known skills the steps build on, ordered by depth, then by the plan.
fn known_before<'a>(
    plan: &StackPlan,
    states: &[StepState],
    tree: &'a SkillTree,
) -> Vec<&'a TreeNode> {
    let have: HashMap<SkillId, &TreeNode> = tree
        .nodes
        .iter()
        .filter(|n| n.state == NodeState::Have)
        .map(|n| (n.id, n))
        .collect();
    let mut picked: Vec<SkillId> = Vec::new();
    let mut todo: Vec<SkillId> = states.iter().map(|x| x.step.skill_id).collect();
    // Plan ids are unique, so each known skill is picked once.
    for k in plan.known.iter().filter(|k| have.contains_key(&k.skill_id)) {
        picked.push(k.skill_id);
        todo.push(k.skill_id);
    }
    while let Some(id) = todo.pop() {
        for e in tree
            .edges
            .iter()
            .filter(|e| e.to == id && have.contains_key(&e.from))
        {
            if !picked.contains(&e.from) {
                picked.push(e.from);
                todo.push(e.from);
            }
        }
    }
    let chosen: HashSet<SkillId> = picked.iter().copied().collect();
    let depth = |id: SkillId| {
        let (mut d, mut at, mut seen) = (0usize, id, HashSet::from([id]));
        while let Some(up) = tree
            .edges
            .iter()
            .find(|e| e.to == at && chosen.contains(&e.from) && !seen.contains(&e.from))
        {
            (d, at) = (d + 1, up.from);
            seen.insert(at);
        }
        d
    };
    let order = |id: SkillId| {
        plan.known
            .iter()
            .position(|k| k.skill_id == id)
            .unwrap_or(usize::MAX)
    };
    picked.sort_by_key(|id| (depth(*id), order(*id), have.get(id).map(|n| n.name.clone())));
    picked
        .iter()
        .filter_map(|id| have.get(id).copied())
        .collect()
}

/// The timeline of `states` on `tree`.
#[must_use]
pub fn timeline(plan: &StackPlan, states: &[StepState], tree: &SkillTree) -> Vec<TimelineItem> {
    let known = known_before(plan, states, tree)
        .into_iter()
        .map(|n| TimelineItem {
            id: n.id,
            name: n.name.clone(),
            caption: if n.caption.contains("you have it") {
                "You have it"
            } else {
                "Learned before"
            }
            .to_owned(),
            state: TimelineState::Known,
            group: "You have".to_owned(),
            is_step: false,
        });
    let steps = states.iter().map(|x| {
        let hours = x.step.hours;
        let (caption, state) = match x.status {
            StepStatus::Done => ("Done".to_owned(), TimelineState::Done),
            StepStatus::Locked if hours > 0 => (format!("{hours} h"), TimelineState::Locked),
            StepStatus::Locked => ("Last".to_owned(), TimelineState::Locked),
            _ if hours > 0 => (format!("Now · {hours} h"), TimelineState::Current),
            _ => ("Now".to_owned(), TimelineState::Current),
        };
        let goal = x.step.tier == 3 && x.status != StepStatus::Done;
        TimelineItem {
            id: x.step.skill_id,
            name: if x.step.tier == 3 {
                x.step.name.clone()
            } else {
                x.step.short.clone()
            },
            caption,
            state: if goal { TimelineState::Goal } else { state },
            group: match x.step.tier {
                1 => "Tier 1",
                2 => "Tier 2",
                _ => "Capstone",
            }
            .to_owned(),
            is_step: true,
        }
    });
    known.chain(steps).collect()
}
