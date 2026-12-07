//! The skill tree DTO (`SkillTree` in the client), shared by the gap and the path timeline.

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::domain::skill_tree::{self as tree, EdgeKind, NodeState};

/// How a node is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SkillTreeNodeState {
    /// The user has it.
    Have,
    /// Finished.
    Done,
    /// The current step.
    InProgress,
    /// Partly known.
    Partly,
    /// Can start.
    Ready,
    /// Waits.
    Locked,
    /// The capstone.
    Goal,
}

/// One node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SkillTreeNode {
    /// The skill.
    pub id: Uuid,
    /// Its name.
    pub name: String,
    /// "Done · 80 XP".
    pub caption: String,
    /// How it is drawn.
    pub state: SkillTreeNodeState,
    /// Its column.
    pub column: u32,
    /// Its row.
    pub row: u32,
    /// What it builds on.
    pub needs: Vec<Uuid>,
    /// What builds on it.
    pub unlocks: Vec<Uuid>,
}

/// A column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SkillTreeColumn {
    /// "tier1".
    pub id: String,
    /// "Tier 1 · Foundations".
    pub title: String,
}

/// A line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SkillTreeEdge {
    /// Learned first.
    pub from: Uuid,
    /// Learned after.
    pub to: Uuid,
    /// `carries_over` or `prerequisite`.
    pub kind: String,
}

/// The tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SkillTree {
    /// Left to right.
    pub columns: Vec<SkillTreeColumn>,
    /// The tallest column.
    pub rows: u32,
    /// Every node.
    pub nodes: Vec<SkillTreeNode>,
    /// Every line.
    pub edges: Vec<SkillTreeEdge>,
}

/// A count as the client's number.
fn small(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

impl From<tree::SkillTree> for SkillTree {
    fn from(t: tree::SkillTree) -> Self {
        let ids = |v: Vec<crate::domain::SkillId>| v.into_iter().map(|id| id.0).collect();
        Self {
            columns: t
                .columns
                .into_iter()
                .map(|(id, title)| SkillTreeColumn { id, title })
                .collect(),
            rows: small(t.rows),
            nodes: t
                .nodes
                .into_iter()
                .map(|n| SkillTreeNode {
                    id: n.id.0,
                    name: n.name,
                    caption: n.caption,
                    state: match n.state {
                        NodeState::Have => SkillTreeNodeState::Have,
                        NodeState::Done => SkillTreeNodeState::Done,
                        NodeState::InProgress => SkillTreeNodeState::InProgress,
                        NodeState::Partly => SkillTreeNodeState::Partly,
                        NodeState::Ready => SkillTreeNodeState::Ready,
                        NodeState::Locked => SkillTreeNodeState::Locked,
                        NodeState::Goal => SkillTreeNodeState::Goal,
                    },
                    column: small(n.column),
                    row: small(n.row),
                    needs: ids(n.needs),
                    unlocks: ids(n.unlocks),
                })
                .collect(),
            edges: t
                .edges
                .into_iter()
                .map(|e| SkillTreeEdge {
                    from: e.from.0,
                    to: e.to.0,
                    kind: match e.kind {
                        EdgeKind::CarriesOver => "carries_over",
                        EdgeKind::Prerequisite => "prerequisite",
                    }
                    .to_owned(),
                })
                .collect(),
        }
    }
}
