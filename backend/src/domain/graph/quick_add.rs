//! "Common for <framework> developers" on Profile → Skills: skills from the home stack's part of
//! the graph, nearest first, never a fixed list (AGENTS.md "Quick-add follows the home stack").

use std::collections::HashSet;
use std::hash::BuildHasher;

use crate::domain::graph::{SkillGraph, SkillRef};
use crate::domain::{SkillId, SkillKind};

/// Tools everyone uses, offered after the home stack's own skills.
const COMMON: [&str; 4] = ["Git", "Docker", "PostgreSQL", "REST API"];
/// How many skills quick-add offers.
const MAX: usize = 4;

/// A quick-add suggestion with the parents the user lacks for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickAddSkill {
    /// The skill.
    pub skill: SkillRef,
    /// Its missing ancestors, outermost first.
    pub parents: Vec<SkillRef>,
}

/// Quick-add for a user with home stack `home` who holds `held`: skills from the home stack's
/// part of the graph, each with the parents the user lacks.
#[must_use]
#[allow(
    clippy::implicit_hasher,
    reason = "the graph's lookups take the default hasher"
)]
pub fn quick_adds(graph: &SkillGraph, home: &str, held: &HashSet<SkillId>) -> Vec<QuickAddSkill> {
    let chain = home_chain(graph, home);
    (quick_add(graph, &chain, held).into_iter())
        .filter_map(|id| {
            let skill = graph.reference(id)?;
            let parents = graph.missing_refs(id, held);
            Some(QuickAddSkill { skill, parents })
        })
        .collect()
}

/// The home stack chain's skills by name ("Python / Django" → Python, Django); names the graph
/// lacks are left out.
#[must_use]
pub fn home_chain(graph: &SkillGraph, home_stack: &str) -> Vec<SkillId> {
    home_stack
        .split(" / ")
        .filter_map(|name| graph.named(name))
        .map(|node| node.id)
        .collect()
}

/// Up to four skills the user lacks: the chain and the graph's parents above it, what builds
/// on each of them (deepest first), then common tools. Minor skills are never offered.
#[must_use]
pub fn quick_add<S: BuildHasher>(
    graph: &SkillGraph,
    chain: &[SkillId],
    owned: &HashSet<SkillId, S>,
) -> Vec<SkillId> {
    let above: Vec<SkillId> = chain
        .first()
        .map(|&root| graph.ancestors(root).into_iter().rev().collect())
        .unwrap_or_default();
    let line: Vec<SkillId> = chain.iter().rev().chain(&above).copied().collect();
    let common = COMMON
        .iter()
        .filter_map(|name| graph.named(name))
        .map(|n| n.id);
    let near = chain
        .iter()
        .chain(&above)
        .copied()
        .chain(line.iter().flat_map(|&id| graph.children(id)))
        .chain(common);
    let mut picked: Vec<SkillId> = Vec::new();
    for id in near {
        let minor = graph.get(id).is_some_and(|n| n.kind == SkillKind::Minor);
        if !owned.contains(&id) && !minor && !picked.contains(&id) {
            picked.push(id);
        }
    }
    picked.truncate(MAX);
    picked
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::graph::lookup::tests::graph;

    #[test]
    fn the_chain_comes_from_the_home_stack_names() {
        let (graph, id) = graph();
        let chain = home_chain(&graph, "JavaScript / TypeScript / Elixir");
        assert_eq!(chain, [id("JavaScript"), id("TypeScript")]);
    }

    #[test]
    fn offers_the_stack_its_children_then_common_tools() {
        let (graph, id) = graph();
        let chain = [id("TypeScript")];
        let owned = HashSet::from([id("TypeScript")]);
        // JavaScript (above), Angular (builds on TypeScript), Node.js (builds on JavaScript), Git.
        let offered = quick_add(&graph, &chain, &owned);
        assert_eq!(
            offered,
            [id("JavaScript"), id("Angular"), id("Node.js"), id("Git")]
        );
        let all: HashSet<_> = graph.sorted().into_iter().map(|n| n.id).collect();
        assert_eq!(quick_add(&graph, &chain, &all), []);
    }

    #[test]
    fn a_newcomer_gets_the_common_tools() {
        let (graph, id) = graph();
        assert_eq!(
            quick_add(&graph, &[], &HashSet::new()),
            [id("Git"), id("PostgreSQL")]
        );
    }
}
