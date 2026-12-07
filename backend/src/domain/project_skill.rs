//! The skills a project needs on top of its stack: suggested from its description by the AI or,
//! labelled, by its words. The user approves or rejects each; only approved ones join the gap
//! and the path.

mod ai;
mod keywords;

pub use ai::{AiProjectSkill, AiProjectSkills};
pub use keywords::{ProjectKeyword, keyword_skills};

use super::graph::{GraphNode, SkillGraph};
use super::stack_plan::StackPlan;
use super::stack_plan::fit::Have;
use super::stack_suggestion::SuggestionSource;
use super::{NewGoal, SkillId, SkillKind, SkillSource};

/// The most skills suggested for a project.
pub const SKILLS_MAX: usize = 5;

/// Where the review of a suggestion stands (`user_gap_items.status`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewStatus {
    /// Waits for the user.
    Suggested,
    /// In the gap.
    Approved,
    /// Turned down.
    Rejected,
    /// Approved, then taken out of the gap.
    Removed,
}

impl ReviewStatus {
    /// Every status.
    const ALL: [Self; 4] = [
        Self::Suggested,
        Self::Approved,
        Self::Rejected,
        Self::Removed,
    ];

    /// The text stored in `user_gap_items.status`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Suggested => "suggested",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Removed => "removed",
        }
    }

    /// The stored text back; `None` for any other.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.as_str() == text)
    }
}

/// A skill suggested for a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectSkill {
    /// The graph skill.
    pub skill_id: SkillId,
    /// Its name.
    pub name: String,
    /// Why the project needs it.
    pub reason: String,
    /// Who suggested it.
    pub source: SuggestionSource,
    /// Where its review stands.
    pub status: ReviewStatus,
}

impl ProjectSkill {
    /// `node`, waiting for review.
    fn new(node: &GraphNode, reason: String, source: SuggestionSource) -> Self {
        Self {
            skill_id: node.id,
            name: node.name.clone(),
            reason,
            source,
            status: ReviewStatus::Suggested,
        }
    }
}

/// A goal as it is stored: what was chosen, and the skills suggested for a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoalStart {
    /// The goal.
    pub goal: NewGoal,
    /// The suggestions, none for a stack or role goal; `None` when the goal comes back and
    /// keeps the ones it has.
    pub suggestions: Option<Vec<ProjectSkill>>,
}

/// The skills that may be suggested next to `plan`, by name: graph skills that are no group,
/// language or minor skill, not in the plan, and neither the user's nor covered by one that
/// builds on them (`PostgreSQL` covers SQL).
#[must_use]
pub fn candidates<'a>(graph: &'a SkillGraph, plan: &StackPlan, have: &Have) -> Vec<&'a GraphNode> {
    let kinds = [SkillKind::Skill, SkillKind::Platform];
    (graph.sorted().into_iter())
        .filter(|n| n.source == SkillSource::Graph && kinds.contains(&n.kind))
        .filter(|n| !have.contains(&n.id) && !plan.skills.iter().any(|s| s.skill_id == n.id))
        .filter(|n| !graph.is_covered(n.id, have))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::graph::lookup::tests::graph;
    use crate::domain::stack_plan::tests::{plan, skill};

    #[test]
    fn statuses_round_trip() {
        for status in ReviewStatus::ALL {
            assert_eq!(ReviewStatus::parse(status.as_str()), Some(status));
        }
        assert_eq!(ReviewStatus::parse("in_gap"), None);
    }

    #[test]
    fn only_new_graph_skills_are_candidates() {
        let (g, id) = graph();
        let mut node = skill("node", &[]);
        node.skill_id = id("Node.js");
        let have = Have::from([id("PostgreSQL")]);
        let found = candidates(&g, &plan(vec![node]), &have);
        let names: Vec<&str> = found.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Angular",
                "CSS",
                "Express",
                "Git",
                "Loop A",
                "Loop B",
                "Tailwind",
                "Terraform"
            ]
        );
    }
}
