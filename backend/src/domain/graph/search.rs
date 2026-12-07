//! The one skill search behind every skill dropdown: graph and custom skills whose name holds
//! the text, each with its chain and the parents the user would add with it, then "add as
//! custom" when no skill has exactly that name.

use std::collections::{HashMap, HashSet};

use crate::domain::graph::{Category, SkillGraph};
use crate::domain::validation::NAME_MAX;
use crate::domain::{Page, PageRequest, SkillId};

/// A skill as a dropdown names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillRef {
    /// The skill.
    pub id: SkillId,
    /// Its name.
    pub name: String,
    /// Its Profile category.
    pub category: Category,
}

impl SkillGraph {
    /// `id` as a dropdown names it; `None` for an unknown id.
    #[must_use]
    pub fn reference(&self, id: SkillId) -> Option<SkillRef> {
        self.get(id).map(|node| SkillRef {
            id,
            name: node.name.clone(),
            category: self.category(id),
        })
    }

    /// The ancestors of `id` the user lacks, as dropdown rows (Django → Python).
    #[must_use]
    pub fn missing_refs(&self, id: SkillId, have: &HashSet<SkillId>) -> Vec<SkillRef> {
        let missing = self.missing_parents(id, have);
        missing
            .into_iter()
            .filter_map(|p| self.reference(p))
            .collect()
    }
}

/// One search result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillOption {
    /// The skill; `None` for "add as custom" (created when picked).
    pub id: Option<SkillId>,
    /// Its name.
    pub name: String,
    /// Its Profile category.
    pub category: Category,
    /// "Add as custom": a skill no one has stored yet.
    pub is_new: bool,
    /// Ancestors the user lacks, outermost first: added with it.
    pub parents: Vec<SkillRef>,
    /// "JavaScript / TypeScript / Angular".
    pub chain: String,
    /// Why it is listed but cannot be picked ("You have it").
    pub unavailable: Option<String>,
}

/// What the caller knows about the user.
#[derive(Debug, Clone, Default)]
pub struct SearchScope {
    /// Left out of the results.
    pub exclude: HashSet<SkillId>,
    /// What the user has: parents in it are not added again.
    pub have: HashSet<SkillId>,
    /// Listed greyed out, with the reason.
    pub taken: HashMap<SkillId, String>,
    /// Offer "add as custom" for text no skill has exactly.
    pub offer_custom: bool,
}

/// The page of matches for `request.q`; empty text finds nothing (each caller has its own
/// suggestions). Pickable matches come first, then by name.
#[must_use]
pub fn search(graph: &SkillGraph, scope: &SearchScope, request: &PageRequest) -> Page<SkillOption> {
    let q = request.q.to_lowercase();
    if q.is_empty() {
        return Page::new(Vec::new(), 0, request);
    }
    let mut hits: Vec<SkillOption> = graph
        .sorted()
        .into_iter()
        .filter(|node| node.source.is_searchable() && node.name.to_lowercase().contains(&q))
        .filter(|node| !scope.exclude.contains(&node.id))
        .map(|node| SkillOption {
            id: Some(node.id),
            name: node.name.clone(),
            category: graph.category(node.id),
            is_new: false,
            parents: graph.missing_refs(node.id, &scope.have),
            chain: graph.chain_label(node.id),
            unavailable: scope.taken.get(&node.id).cloned(),
        })
        .collect();
    hits.sort_by_key(|hit| hit.unavailable.is_some());
    // A plan step's name ("Cargo") is offered as a custom skill, which then resolves to it.
    let listed = graph
        .named(&q)
        .is_some_and(|node| node.source.is_searchable());
    if scope.offer_custom && !listed {
        let name: String = request.q.chars().take(NAME_MAX).collect();
        hits.push(SkillOption {
            id: None,
            chain: name.clone(),
            name,
            category: Category::Custom,
            is_new: true,
            parents: Vec::new(),
            unavailable: None,
        });
    }
    Page::slice(hits, request)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::graph::lookup::tests::graph;

    fn request(q: &str, cursor: Option<&str>, limit: u32) -> PageRequest {
        PageRequest::parse(Some(q), cursor, Some(limit)).unwrap()
    }

    #[test]
    fn matches_carry_their_chain_and_missing_parents() {
        let (graph, id) = graph();
        let scope = SearchScope {
            have: HashSet::from([id("JavaScript")]),
            ..SearchScope::default()
        };
        let page = search(&graph, &scope, &request("ang", None, 20));
        assert_eq!(page.total, 1);
        let angular = &page.items[0];
        assert_eq!(angular.chain, "JavaScript / TypeScript / Angular");
        assert_eq!(angular.parents[0].name, "TypeScript");
        assert_eq!(angular.parents.len(), 1);
        assert_eq!(graph.reference(id("Nope")), None);
        assert_eq!(
            (angular.category, angular.is_new),
            (Category::Framework, false)
        );
    }

    #[test]
    fn empty_text_finds_nothing_and_excluded_skills_stay_out() {
        let (graph, id) = graph();
        assert_eq!(
            search(&graph, &SearchScope::default(), &request("  ", None, 20)).total,
            0
        );
        let scope = SearchScope {
            exclude: HashSet::from([id("PostgreSQL")]),
            ..SearchScope::default()
        };
        let names: Vec<_> = search(&graph, &scope, &request("sql", None, 20))
            .items
            .into_iter()
            .map(|o| o.name)
            .collect();
        assert_eq!(names, ["SQL"]);
    }

    #[test]
    fn taken_skills_are_listed_last_with_the_reason() {
        let (graph, id) = graph();
        let taken = HashMap::from([(id("Node.js"), "You have it".to_owned())]);
        let scope = SearchScope {
            taken,
            ..SearchScope::default()
        };
        let page = search(&graph, &scope, &request("s", None, 20));
        let last = page.items.last().unwrap();
        assert_eq!(
            (last.name.as_str(), last.unavailable.as_deref()),
            ("Node.js", Some("You have it"))
        );
    }

    #[test]
    fn text_no_skill_has_is_offered_as_custom_on_the_last_page() {
        let (graph, _) = graph();
        let scope = SearchScope {
            offer_custom: true,
            ..SearchScope::default()
        };
        let page = search(&graph, &scope, &request("Elixir", None, 20));
        let custom = &page.items[0];
        assert_eq!(
            (custom.id, custom.is_new, custom.category),
            (None, true, Category::Custom)
        );
        assert_eq!(custom.name, "Elixir");
        let exact = search(&graph, &scope, &request("git", None, 20));
        assert!(
            exact.items.iter().all(|o| !o.is_new),
            "Git exists, so no custom row"
        );
        let plan = search(&graph, &scope, &request("cargo", None, 20));
        assert_eq!(
            plan.items.len(),
            1,
            "a plan step is not listed, only offered"
        );
        assert!(plan.items[0].is_new);
        let first = search(&graph, &scope, &request("s", None, 2));
        assert_eq!(first.next_cursor.as_deref(), Some("2"));
        let past = search(&graph, &scope, &request("s", Some("999"), 2));
        assert_eq!(past.items.len(), 0);
        assert!(first.total > 2);
    }
}
