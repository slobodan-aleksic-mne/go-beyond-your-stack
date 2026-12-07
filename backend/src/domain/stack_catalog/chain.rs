//! The home stacks a profile can choose, and the goal stacks: a language from a `STACK_TIERS.md`
//! row, then optionally a framework under it, and one under that ("JavaScript / Node.js /
//! Express.js"), following the stored graph as it is. Distance uses the root row only.

use std::collections::HashMap;

use crate::domain::graph::SkillGraph;
use crate::domain::{SkillId, SkillKind, SkillSource};

/// A home stack row with its language skill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackRow {
    /// "C# (.NET)".
    pub name: String,
    /// Its language ("C#"; a stack skill for rows the graph lacks).
    pub language: SkillId,
}

/// One chain: "Python / Django".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackChain {
    /// "Python / Django".
    pub label: String,
    /// The tiers row distance is measured from.
    pub row: String,
    /// The skills, language first.
    pub ids: Vec<SkillId>,
    /// Their names as the label shows them ("Go", not "Golang").
    pub names: Vec<String>,
}

/// The skills a chain continues with after `id`: graph and stack skills that are not languages
/// and not minor, by name.
#[must_use]
pub fn chain_children(graph: &SkillGraph, id: SkillId) -> Vec<SkillId> {
    graph
        .children(id)
        .into_iter()
        .filter(|child| {
            graph.get(*child).is_some_and(|n| {
                !matches!(n.kind, SkillKind::Language | SkillKind::Minor)
                    && matches!(n.source, SkillSource::Graph | SkillSource::Stack)
            })
        })
        .collect()
}

/// "Golang" shows as "Go".
fn shown(name: &str) -> String {
    if name == "Golang" { "Go" } else { name }.to_owned()
}

/// The languages above `id`, outermost first (TypeScript → JavaScript).
fn languages_above(graph: &SkillGraph, id: SkillId) -> Vec<SkillId> {
    let is_language = |p: &SkillId| graph.get(*p).is_some_and(|n| n.kind == SkillKind::Language);
    let mut up = Vec::new();
    let mut at = id;
    while let Some(p) = graph.get(at).and_then(|n| n.parent) {
        if !is_language(&p) || up.contains(&p) || p == id {
            break;
        }
        up.push(p);
        at = p;
    }
    up.reverse();
    up
}

/// Every chain: each row's language and everything under it, depth first by name. A language
/// under another one (TypeScript under JavaScript) starts its chains at that parent and lists
/// them right after the parent's.
#[must_use]
pub fn chains(graph: &SkillGraph, rows: &[StackRow]) -> Vec<StackChain> {
    let name = |id: SkillId| graph.get(id).map_or_else(String::new, |n| shown(&n.name));
    let mut ordered: Vec<&StackRow> = rows.iter().collect();
    ordered.sort_by_key(|row| languages_above(graph, row.language).len());
    let mut out: Vec<StackChain> = Vec::new();
    let mut placed: HashMap<SkillId, usize> = HashMap::new();
    for row in ordered {
        let mut ids = languages_above(graph, row.language);
        let parent_end = ids.last().and_then(|p| placed.get(p)).copied();
        ids.push(row.language);
        let start = out.len();
        let mut stack = vec![ids];
        while let Some(ids) = stack.pop() {
            let last = ids[ids.len() - 1];
            let children = chain_children(graph, last).into_iter().rev();
            for child in children.filter(|child| !ids.contains(child)) {
                stack.push([ids.clone(), vec![child]].concat());
            }
            let names: Vec<String> = ids.iter().map(|&id| name(id)).collect();
            out.push(StackChain {
                label: names.join(" / "),
                row: row.name.clone(),
                ids,
                names,
            });
        }
        let count = out.len() - start;
        if let Some(at) = parent_end {
            let added = out.split_off(start);
            out.splice(at..at, added);
            for end in placed.values_mut().filter(|end| **end >= at) {
                *end += count;
            }
        }
        placed.insert(row.language, parent_end.unwrap_or(start) + count);
    }
    out
}

/// The goal key of a chain with no hand-written plan: "Python / Django" → "g-python-django".
#[must_use]
pub fn graph_key(label: &str) -> String {
    let text = label
        .to_lowercase()
        .replace('#', "sharp")
        .replace('+', "plus");
    let mut key = String::from("g-");
    for part in text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|p| !p.is_empty())
    {
        if key.len() > 2 {
            key.push('-');
        }
        key.push_str(part);
    }
    key
}
