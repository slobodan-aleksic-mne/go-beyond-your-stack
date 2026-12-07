//! What makes the two seed files contradict each other. The files ship with the app, so any of
//! these stops startup with the reason instead of storing a broken graph.

use std::collections::{HashMap, HashSet};

use super::{GraphRow, SkillKinds};

/// Seed data that contradicts itself.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GraphError {
    /// Two rows share an id.
    #[error("skills.json has id {0} twice")]
    DuplicateId(i32),
    /// Two rows share a name, ignoring case (names are unique in the database).
    #[error("skills.json has the name {0} twice")]
    DuplicateName(String),
    /// A name in `skill_kinds.json` is not in `skills.json`.
    #[error("skill_kinds.json names {0}, which skills.json does not have")]
    UnknownName(String),
    /// A parent has no kind, so its links would have no meaning.
    #[error("{0} is a parent in skills.json but has no kind in skill_kinds.json")]
    UnclassifiedParent(String),
    /// A `reversed` entry whose child is not under that parent in `skills.json`.
    #[error("skill_kinds.json reverses {0} → {1}, but skills.json has no such link")]
    UnmatchedReversal(String, String),
    /// Two `reversed` entries give the same skill a new parent.
    #[error("skill_kinds.json reverses two links under {0}")]
    ReversedTwice(String),
    /// Following parents from this skill comes back to it.
    #[error("the parents of {0} form a cycle")]
    Cycle(String),
}

/// The rows by id, once ids and names are unique and every name `kinds` uses exists.
pub(super) fn rows_by_id<'a>(
    rows: &'a [GraphRow],
    kinds: &SkillKinds,
) -> Result<HashMap<i32, &'a GraphRow>, GraphError> {
    let mut by_id = HashMap::new();
    let mut names = HashSet::new();
    for row in rows {
        if by_id.insert(row.id, row).is_some() {
            return Err(GraphError::DuplicateId(row.id));
        }
        if !names.insert(row.name.to_lowercase()) {
            return Err(GraphError::DuplicateName(row.name.clone()));
        }
    }
    let exact: HashSet<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    match kinds.names().find(|name| !exact.contains(name.as_str())) {
        Some(unknown) => Err(GraphError::UnknownName(unknown.clone())),
        None => Ok(by_id),
    }
}

/// Every `reversed` entry turns round exactly one real link, and no skill gets two new parents.
pub(super) fn reversals(rows: &[GraphRow], kinds: &SkillKinds) -> Result<(), GraphError> {
    let id_of: HashMap<&str, i32> = rows.iter().map(|row| (row.name.as_str(), row.id)).collect();
    let mut parents = HashSet::new();
    for (parent, child) in &kinds.reversed {
        let linked = rows
            .iter()
            .any(|row| row.name == *child && row.parent_id == id_of.get(parent.as_str()).copied());
        if !linked {
            return Err(GraphError::UnmatchedReversal(parent.clone(), child.clone()));
        }
        if !parents.insert(parent) {
            return Err(GraphError::ReversedTwice(parent.clone()));
        }
    }
    Ok(())
}

/// No chain of parents loops back on itself.
pub(super) fn acyclic(
    parent_of: &HashMap<i32, i32>,
    by_id: &HashMap<i32, &GraphRow>,
) -> Result<(), GraphError> {
    for &start in parent_of.keys() {
        let mut seen = HashSet::from([start]);
        let mut current = start;
        while let Some(&parent) = parent_of.get(&current) {
            if !seen.insert(parent) {
                return Err(GraphError::Cycle(by_id[&start].name.clone()));
            }
            current = parent;
        }
    }
    Ok(())
}
