//! Graph links the tree draws besides the plan's own prerequisites: each skill on the left
//! hangs under its nearest shown graph ancestor (JavaScript → TypeScript → Angular), and a step
//! whose prerequisites the user has is fed by its nearest known graph ancestor (JavaScript →
//! Node.js).

use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;

use super::{TreeEdge, needs};
use crate::domain::graph::SkillGraph;
use crate::domain::{SkillId, SkillSource};

/// How deep an ancestor is looked for.
const DEPTH: usize = 12;

/// Who each skill builds on: its graph parent; a plan's own step ("rust-tooling", its capstone)
/// belongs to the plan's language.
#[derive(Debug, Clone, Copy)]
pub struct Lineage<'a> {
    /// Every stored skill.
    pub graph: &'a SkillGraph,
    /// The plan's language, if the plan has one.
    pub language: Option<SkillId>,
}

impl Lineage<'_> {
    /// The skill `id` builds on.
    #[must_use]
    pub fn parent(&self, id: SkillId) -> Option<SkillId> {
        let node = self.graph.get(id)?;
        match (node.parent, node.source) {
            (Some(parent), _) => Some(parent),
            (None, SkillSource::Plan(_)) => self.language.filter(|l| *l != id),
            _ => None,
        }
    }

    /// Whether the graph itself places `id` under a parent.
    #[must_use]
    pub fn has_graph_parent(&self, id: SkillId) -> bool {
        self.graph.get(id).is_some_and(|n| n.parent.is_some())
    }

    /// The closest ancestor of `id` that is in `among`.
    #[must_use]
    pub fn nearest_in<S: BuildHasher>(
        &self,
        id: SkillId,
        among: &HashSet<SkillId, S>,
    ) -> Option<SkillId> {
        let mut up = self.parent(id);
        for _ in 0..DEPTH {
            let p = up?;
            if among.contains(&p) {
                return Some(p);
            }
            up = self.parent(p);
        }
        None
    }
}

/// A step as the links see it.
#[derive(Debug, Clone)]
pub struct FedStep {
    /// The skill.
    pub id: SkillId,
    /// 1, 2 or 3 (the capstone).
    pub tier: u8,
    /// Whether it still needs a step.
    pub has_needs: bool,
    /// Prerequisites that left the plan because the user has them.
    pub known_needs: Vec<SkillId>,
}

/// Lines for what the user already has; all are real prerequisites. Known skills keep their plan
/// links; a step with nothing left before it hangs under its nearest known graph ancestor, else
/// under the prerequisites it kept, else its language; a capstone with nothing left before it
/// hangs under the known skills nothing builds on.
#[must_use]
pub fn feeds_of<S: BuildHasher>(
    lineage: &Lineage<'_>,
    steps: &[FedStep],
    left: &HashSet<SkillId, S>,
    known: &[TreeEdge],
    tree: &[TreeEdge],
) -> Vec<TreeEdge> {
    let mut out: Vec<TreeEdge> = known
        .iter()
        .filter(|e| left.contains(&e.from) && left.contains(&e.to))
        .copied()
        .collect();
    for step in steps.iter().filter(|s| !s.has_needs) {
        let up = lineage.nearest_in(step.id, left);
        let exact: Vec<SkillId> = step
            .known_needs
            .iter()
            .filter(|n| left.contains(n))
            .copied()
            .collect();
        if let (true, Some(up)) = (lineage.has_graph_parent(step.id), up) {
            out.push(needs(up, step.id));
        } else if !exact.is_empty() {
            out.extend(exact.into_iter().map(|from| needs(from, step.id)));
        } else if let Some(up) = up {
            out.push(needs(up, step.id));
        } else if step.tier == 3 {
            let mut parents: HashSet<SkillId> = tree
                .iter()
                .chain(out.iter())
                .filter(|e| left.contains(&e.to))
                .map(|e| e.from)
                .collect();
            parents.extend(left.iter().filter_map(|id| lineage.nearest_in(*id, left)));
            let mut leaves: Vec<SkillId> = left
                .iter()
                .filter(|id| !parents.contains(id))
                .copied()
                .collect();
            leaves.sort_by_key(|id| id.0);
            out.extend(leaves.into_iter().map(|from| needs(from, step.id)));
        }
    }
    out
}

/// Plan id → skill, for turning a plan's needs into tree ids.
pub type PlanIds = HashMap<String, SkillId>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::graph::lookup::tests::graph;

    /// A step with nothing left before it.
    fn fed(id: SkillId, tier: u8, known_needs: Vec<SkillId>) -> FedStep {
        FedStep {
            id,
            tier,
            has_needs: false,
            known_needs,
        }
    }

    #[test]
    fn plan_steps_belong_to_the_language_and_loops_end() {
        let (g, id) = graph();
        let lineage = Lineage {
            graph: &g,
            language: Some(id("JavaScript")),
        };
        assert_eq!(lineage.parent(id("Cargo")), Some(id("JavaScript")));
        assert_eq!(lineage.parent(id("Git")), None);
        assert!(!lineage.has_graph_parent(id("Cargo")));
        let left = HashSet::from([id("Git")]);
        assert_eq!(lineage.nearest_in(id("Loop A"), &left), None);
    }

    #[test]
    fn steps_hang_under_a_graph_ancestor_their_kept_needs_or_the_language() {
        let (g, id) = graph();
        let lineage = Lineage {
            graph: &g,
            language: Some(id("JavaScript")),
        };
        let left = HashSet::from([id("JavaScript"), id("Git"), id("TypeScript")]);
        let known = [
            needs(id("JavaScript"), id("TypeScript")),
            needs(id("SQL"), id("Git")),
        ];
        let steps = [
            fed(id("Angular"), 2, Vec::new()),
            fed(id("PostgreSQL"), 2, vec![id("Git")]),
            fed(id("Cargo"), 1, Vec::new()),
        ];
        let out = feeds_of(&lineage, &steps, &left, &known, &[]);
        assert_eq!(
            out,
            [
                needs(id("JavaScript"), id("TypeScript")),
                needs(id("TypeScript"), id("Angular")),
                needs(id("Git"), id("PostgreSQL")),
                needs(id("JavaScript"), id("Cargo")),
            ]
        );
    }

    #[test]
    fn a_capstone_with_nothing_before_it_hangs_under_the_leaves() {
        let (g, id) = graph();
        let lineage = Lineage {
            graph: &g,
            language: None,
        };
        let left = HashSet::from([id("JavaScript"), id("TypeScript"), id("Git")]);
        let capstone = SkillId(uuid::Uuid::nil());
        let tree = [
            needs(id("Git"), id("Angular")),
            needs(id("JavaScript"), id("Git")),
        ];
        let out = feeds_of(&lineage, &[fed(capstone, 3, Vec::new())], &left, &[], &tree);
        let mut from: Vec<SkillId> = out.iter().map(|e| e.from).collect();
        from.sort_by_key(|id| id.0);
        let mut leaves = vec![id("TypeScript"), id("Git")];
        leaves.sort_by_key(|id| id.0);
        assert_eq!(
            from, leaves,
            "JavaScript has skills under it; a line to a step does not count"
        );
        let none = feeds_of(&lineage, &[fed(capstone, 2, Vec::new())], &left, &[], &[]);
        assert_eq!(none, []);
    }
}
