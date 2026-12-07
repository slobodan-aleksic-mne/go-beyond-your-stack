//! The gap's skill tree: what the user has on the left, then Tier 1, Tier 2 and the goal, each
//! node placed in a column and a row, with the lines between them. The API lays it out; React
//! only draws it.

use crate::domain::SkillId;

pub mod columns;
pub mod links;
pub mod stack;

pub use links::Lineage;
pub use stack::{TreeInput, stack_tree};

/// How a node is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeState {
    /// The user has it.
    Have,
    /// A finished step.
    Done,
    /// The current step.
    InProgress,
    /// Partly known through carry-over.
    Partly,
    /// Nothing before it is open.
    Ready,
    /// Waits for steps before it.
    Locked,
    /// The capstone.
    Goal,
}

/// What a line means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeKind {
    /// A known skill makes the step easier.
    CarriesOver,
    /// Learn `from` before `to`.
    Prerequisite,
}

/// One node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeNode {
    /// The skill.
    pub id: SkillId,
    /// Its name.
    pub name: String,
    /// "Done · 80 XP".
    pub caption: String,
    /// How it is drawn.
    pub state: NodeState,
    /// Its column.
    pub column: usize,
    /// Its row in the column.
    pub row: usize,
    /// What it builds on.
    pub needs: Vec<SkillId>,
    /// What builds on it.
    pub unlocks: Vec<SkillId>,
}

/// One line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeEdge {
    /// Learned first.
    pub from: SkillId,
    /// Learned after.
    pub to: SkillId,
    /// What it means.
    pub kind: EdgeKind,
}

/// The tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillTree {
    /// (id, title) per column, left to right.
    pub columns: Vec<(String, String)>,
    /// The tallest column's row count.
    pub rows: usize,
    /// Every node.
    pub nodes: Vec<TreeNode>,
    /// Every line, each once.
    pub edges: Vec<TreeEdge>,
}

/// A prerequisite line.
#[must_use]
pub fn needs(from: SkillId, to: SkillId) -> TreeEdge {
    TreeEdge {
        from,
        to,
        kind: EdgeKind::Prerequisite,
    }
}

/// `list` with `more` added, each id once, in first-seen order.
fn merged(list: &[SkillId], more: impl Iterator<Item = SkillId>) -> Vec<SkillId> {
    let mut out = list.to_vec();
    for id in more {
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

impl SkillTree {
    /// Adds the lines not drawn yet (first ones first) and keeps every node's needs and unlocks
    /// in step with them.
    #[must_use]
    pub fn with_edges(mut self, extra: &[TreeEdge]) -> Self {
        let mut added: Vec<TreeEdge> = Vec::new();
        for edge in extra {
            let drawn = |e: &TreeEdge| e.from == edge.from && e.to == edge.to;
            if !self.edges.iter().any(drawn) && !added.iter().any(drawn) {
                added.push(*edge);
            }
        }
        for node in &mut self.nodes {
            let id = node.id;
            node.needs = merged(
                &node.needs,
                added.iter().filter(|e| e.to == id).map(|e| e.from),
            );
            node.unlocks = merged(
                &node.unlocks,
                added.iter().filter(|e| e.from == id).map(|e| e.to),
            );
        }
        added.append(&mut self.edges);
        self.edges = added;
        self
    }

    /// Leaves out columns with no nodes (the goal column always stays) and renumbers the rest.
    #[must_use]
    pub fn without_empty_columns(mut self) -> Self {
        let keep: Vec<usize> = (0..self.columns.len())
            .filter(|i| self.columns[*i].0 == "goal" || self.nodes.iter().any(|n| n.column == *i))
            .collect();
        for node in &mut self.nodes {
            node.column = keep.iter().position(|c| *c == node.column).unwrap_or(0);
        }
        self.columns = keep.iter().map(|i| self.columns[*i].clone()).collect();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A node `id` in `column` that needs `needs`.
    fn node(id: u128, column: usize, needs: &[u128]) -> TreeNode {
        TreeNode {
            id: SkillId(uuid::Uuid::from_u128(id)),
            name: id.to_string(),
            caption: String::new(),
            state: NodeState::Locked,
            column,
            row: 0,
            needs: needs
                .iter()
                .map(|n| SkillId(uuid::Uuid::from_u128(*n)))
                .collect(),
            unlocks: Vec::new(),
        }
    }

    /// Skill `n`.
    fn s(n: u128) -> SkillId {
        SkillId(uuid::Uuid::from_u128(n))
    }

    #[test]
    fn extra_lines_are_added_once_and_kept_in_step_with_the_nodes() {
        let tree = SkillTree {
            columns: vec![
                ("stack".into(), "Your stack".into()),
                ("goal".into(), "Goal".into()),
            ],
            rows: 1,
            nodes: vec![node(1, 0, &[]), node(2, 1, &[1])],
            edges: vec![needs(s(1), s(2))],
        };
        let extra = [needs(s(1), s(2)), needs(s(3), s(2)), needs(s(3), s(2))];
        let tree = tree.with_edges(&extra);
        assert_eq!(tree.edges, [needs(s(3), s(2)), needs(s(1), s(2))]);
        assert_eq!(tree.nodes[1].needs, [s(1), s(3)]);
        assert_eq!(merged(&[s(1)], [s(1), s(2)].into_iter()), [s(1), s(2)]);
    }

    #[test]
    fn empty_columns_leave_but_the_goal_stays() {
        let tree = SkillTree {
            columns: vec![
                ("stack".into(), "Your stack".into()),
                ("tier1".into(), "Tier 1".into()),
                ("goal".into(), "Goal".into()),
            ],
            rows: 1,
            nodes: vec![node(1, 1, &[])],
            edges: Vec::new(),
        }
        .without_empty_columns();
        let ids: Vec<&str> = tree.columns.iter().map(|c| c.0.as_str()).collect();
        assert_eq!(ids, ["tier1", "goal"]);
        assert_eq!(tree.nodes[0].column, 0);
    }
}
