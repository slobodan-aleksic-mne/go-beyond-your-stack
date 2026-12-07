//! Which code comparison a step shows: its hand-written pair; else, for a framework, the same
//! feature in a framework the user knows; else, for a Tier 1 step, the same task in the home
//! language and the goal's.

use std::collections::BTreeSet;

use super::LanguageSide;
use crate::domain::stack_catalog::StackCatalog;
use crate::domain::stack_plan::CodePair;
use crate::domain::stack_plan::steps::Step;

/// What the pick needs to know about the user and the goal.
#[derive(Debug, Clone, Copy)]
pub struct CodeFacts<'a> {
    /// The home stack as stored ("Python / Django").
    pub home_stack: Option<&'a str>,
    /// The goal's plan key.
    pub goal: &'a str,
    /// The step's skill as the graph names it ("Laravel").
    pub name: &'a str,
    /// Every skill the user knows, by name.
    pub known: &'a BTreeSet<String>,
}

/// The comparison for `step`, with the known framework it starts from when it is one.
#[must_use]
pub fn step_code(
    catalog: &StackCatalog,
    step: &Step,
    facts: CodeFacts<'_>,
) -> Option<(Option<String>, CodePair)> {
    let skill = step.skill.as_ref()?;
    if let Some(code) = &skill.code {
        return Some((None, code.clone()));
    }
    let snippets = &catalog.snippets;
    if skill.tier != 1 {
        let home = facts.home_stack.and_then(|h| catalog.home_chain(h));
        // The home stack's frameworks first (deepest first), then any other known one.
        let preferred = home.map(|c| c.names.iter().rev().cloned().collect::<Vec<_>>());
        let ordered: Vec<String> = (preferred.unwrap_or_default().into_iter())
            .chain(snippets.frameworks.keys().cloned())
            .filter(|n| facts.known.contains(n))
            .collect();
        let pair = snippets.framework_pair(&step.id, facts.name, &ordered)?;
        return Some((Some(pair.0), pair.1));
    }
    let home_row = &catalog.home_chain(facts.home_stack?)?.row;
    let goal_row = catalog.goal_row(facts.goal)?;
    let label = |row: &str| -> Option<String> { catalog.home_chain(row)?.names.last().cloned() };
    let (home_label, goal_label) = (label(home_row)?, label(goal_row)?);
    let home = LanguageSide {
        row: home_row,
        label: &home_label,
    };
    let goal = LanguageSide {
        row: goal_row,
        label: &goal_label,
    };
    snippets.language_pair(home, goal).map(|p| (None, p))
}
