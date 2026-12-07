//! What has to be learned before a skill, given what the user knows.

use std::collections::HashSet;

use super::SkillGraph;
use crate::domain::{SkillId, SkillKind};

impl SkillGraph {
    /// Whether the user has a skill that builds on `id` (`PostgreSQL` covers SQL).
    #[must_use]
    #[allow(
        clippy::implicit_hasher,
        reason = "every caller holds the plans' `Have` set"
    )]
    pub fn is_covered(&self, id: SkillId, have: &HashSet<SkillId>) -> bool {
        have.iter().any(|h| self.ancestors(*h).contains(&id))
    }

    /// The parents to learn before `id`, outermost first: the missing ones up to the nearest in
    /// `known` (the user's skills and the plan's steps), without groups (only a category) and
    /// without those a skill in `have` (the user's own) covers.
    #[must_use]
    #[allow(
        clippy::implicit_hasher,
        reason = "every caller holds the plans' `Have` set"
    )]
    pub fn parents_to_learn(
        &self,
        id: SkillId,
        known: &HashSet<SkillId>,
        have: &HashSet<SkillId>,
    ) -> Vec<SkillId> {
        let group = |p: SkillId| self.get(p).is_some_and(|n| n.kind == SkillKind::Group);
        (self.missing_parents(id, known).into_iter())
            .filter(|p| !group(*p) && !self.is_covered(*p, have))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::graph::lookup::tests::graph;

    #[test]
    fn groups_and_covered_parents_are_never_learned_first() {
        let (g, id) = graph();
        let first = |name: &str, known: &[&str], have: &[&str]| {
            let set = |names: &[&str]| names.iter().map(|n| id(n)).collect::<HashSet<_>>();
            g.parents_to_learn(id(name), &set(known), &set(have))
        };
        assert_eq!(
            first("Express", &[], &[]),
            [id("JavaScript"), id("Node.js")]
        );
        assert_eq!(first("Express", &["Node.js"], &[]), []);
        assert_eq!(first("Express", &[], &["Angular"]), [id("Node.js")]);
        assert_eq!(first("Terraform", &[], &[]), [], "DevOps is a group");
    }

    #[test]
    fn a_skill_covers_what_it_builds_on_but_not_itself() {
        let (g, id) = graph();
        let have = HashSet::from([id("PostgreSQL")]);
        assert!(g.is_covered(id("SQL"), &have));
        assert!(!g.is_covered(id("PostgreSQL"), &have));
    }
}
