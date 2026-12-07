//! The stored skill graph in memory: parent chains, what builds on a skill, and categories.
//! Every walk up the parents stops at a repeated skill, so stored data can never loop.

use std::collections::{HashMap, HashSet};

use crate::domain::graph::category::Category;
use crate::domain::{SkillId, SkillKind, SkillSource};

/// One stored skill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphNode {
    /// The skill.
    pub id: SkillId,
    /// Its name.
    pub name: String,
    /// Its kind from `skill_kinds.json` (`Skill` for custom skills).
    pub kind: SkillKind,
    /// Its parent, if any.
    pub parent: Option<SkillId>,
    /// Where it comes from: the graph, a user, or the plan catalog.
    pub source: SkillSource,
}

/// Every stored skill, by id.
#[derive(Debug, Clone, Default)]
pub struct SkillGraph {
    nodes: HashMap<SkillId, GraphNode>,
}

impl SkillGraph {
    /// The graph of `nodes`.
    #[must_use]
    pub fn new(nodes: Vec<GraphNode>) -> Self {
        Self {
            nodes: nodes.into_iter().map(|node| (node.id, node)).collect(),
        }
    }

    /// One skill.
    #[must_use]
    pub fn get(&self, id: SkillId) -> Option<&GraphNode> {
        self.nodes.get(&id)
    }

    /// A skill by name, ignoring case.
    #[must_use]
    pub fn named(&self, name: &str) -> Option<&GraphNode> {
        let name = name.trim().to_lowercase();
        self.nodes
            .values()
            .find(|node| node.name.to_lowercase() == name)
    }

    /// Every skill, sorted by name.
    #[must_use]
    pub fn sorted(&self) -> Vec<&GraphNode> {
        let mut nodes: Vec<_> = self.nodes.values().collect();
        nodes.sort_by_key(|node| node.name.to_lowercase());
        nodes
    }

    /// The skill's ancestors, outermost first (Angular → JavaScript, TypeScript).
    #[must_use]
    pub fn ancestors(&self, id: SkillId) -> Vec<SkillId> {
        let mut up = Vec::new();
        let mut parent = self.get(id).and_then(|node| node.parent);
        while let Some(p) = parent.filter(|p| *p != id && !up.contains(p)) {
            up.push(p);
            parent = self.get(p).and_then(|node| node.parent);
        }
        up.reverse();
        up
    }

    /// The ancestors the user lacks, outermost first, up to the nearest one they have
    /// (Express → JavaScript, Node.js; with JavaScript held: Node.js). Never a group: "DevOps" is
    /// only a category.
    #[must_use]
    pub fn missing_parents(&self, id: SkillId, have: &HashSet<SkillId>) -> Vec<SkillId> {
        let up = self.ancestors(id);
        let from = (up.iter().rposition(|p| have.contains(p))).map_or(0, |at| at + 1);
        let group = |p: &SkillId| self.get(*p).is_some_and(|n| n.kind == SkillKind::Group);
        up[from..].iter().copied().filter(|p| !group(p)).collect()
    }

    /// "JavaScript / TypeScript / Angular": the skill with all its ancestors.
    #[must_use]
    pub fn chain_label(&self, id: SkillId) -> String {
        let mut ids = self.ancestors(id);
        ids.push(id);
        let names: Vec<_> = ids
            .iter()
            .filter_map(|p| self.get(*p))
            .map(|n| n.name.as_str())
            .collect();
        names.join(" / ")
    }

    /// The skills among `ids` that build on `id`, at any depth.
    #[must_use]
    pub fn descendants_in(&self, id: SkillId, ids: &[SkillId]) -> Vec<SkillId> {
        ids.iter()
            .copied()
            .filter(|&other| self.ancestors(other).contains(&id))
            .collect()
    }

    /// The skill's direct children, by name.
    #[must_use]
    pub fn children(&self, id: SkillId) -> Vec<SkillId> {
        self.sorted()
            .into_iter()
            .filter(|n| n.parent == Some(id))
            .map(|n| n.id)
            .collect()
    }

    /// The skill's Profile category: custom, a language, named, under a named parent, then a
    /// framework when it has a parent or tooling when it has none.
    #[must_use]
    pub fn category(&self, id: SkillId) -> Category {
        let Some(node) = self.get(id) else {
            return Category::Custom;
        };
        match node.source {
            SkillSource::Custom => return Category::Custom,
            SkillSource::Plan(category) => return category,
            SkillSource::Graph | SkillSource::Stack => {}
        }
        if node.kind == SkillKind::Language {
            return Category::Language;
        }
        if let Some(category) = Category::by_name(&node.name) {
            return category;
        }
        let parent = node.parent.and_then(|p| self.get(p));
        match parent.and_then(|p| Category::by_name(&p.name)) {
            Some(category) if category != Category::Language => category,
            _ if parent.is_some() => Category::Framework,
            _ => Category::Tooling,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// JavaScript → TypeScript → Angular, JavaScript → Node.js → Express, SQL → PostgreSQL,
    /// DevOps → Terraform, Git alone, a custom skill, and Loop A ↔ Loop B.
    pub(crate) fn graph() -> (SkillGraph, impl Fn(&str) -> SkillId) {
        let rows = [
            ("JavaScript", SkillKind::Language, None),
            ("TypeScript", SkillKind::Language, Some("JavaScript")),
            ("Angular", SkillKind::Skill, Some("TypeScript")),
            ("Node.js", SkillKind::Platform, Some("JavaScript")),
            ("Express", SkillKind::Skill, Some("Node.js")),
            ("SQL", SkillKind::Platform, None),
            ("PostgreSQL", SkillKind::Skill, Some("SQL")),
            ("DevOps", SkillKind::Group, None),
            ("Terraform", SkillKind::Skill, Some("DevOps")),
            ("CSS", SkillKind::Platform, None),
            ("Tailwind", SkillKind::Skill, Some("CSS")),
            ("Git", SkillKind::Skill, None),
            ("Loop A", SkillKind::Skill, Some("Loop B")),
            ("Loop B", SkillKind::Skill, Some("Loop A")),
        ];
        let id = |name: &str| {
            SkillId(uuid::Uuid::new_v5(
                &uuid::Uuid::NAMESPACE_OID,
                name.as_bytes(),
            ))
        };
        let mut nodes: Vec<_> = rows
            .iter()
            .map(|(name, kind, parent)| GraphNode {
                id: id(name),
                name: (*name).into(),
                kind: *kind,
                parent: parent.map(id),
                source: SkillSource::Graph,
            })
            .collect();
        nodes.push(GraphNode {
            id: id("My tool"),
            name: "My tool".into(),
            kind: SkillKind::Skill,
            parent: None,
            source: SkillSource::Custom,
        });
        nodes.push(GraphNode {
            id: id("Cargo"),
            name: "Cargo".into(),
            kind: SkillKind::Skill,
            parent: None,
            source: SkillSource::Plan(Category::Tooling),
        });
        (SkillGraph::new(nodes), id)
    }

    #[test]
    fn chains_run_from_the_root_language() {
        let (graph, id) = graph();
        assert_eq!(
            graph.ancestors(id("Angular")),
            [id("JavaScript"), id("TypeScript")]
        );
        assert_eq!(
            graph.chain_label(id("Angular")),
            "JavaScript / TypeScript / Angular"
        );
        assert_eq!(graph.chain_label(id("Git")), "Git");
        assert_eq!(graph.ancestors(id("Nope")), []);
        assert_eq!(
            graph.named(" postgresql ").map(|n| n.id),
            Some(id("PostgreSQL"))
        );
        assert!(graph.get(id("Git")).is_some());
    }

    #[test]
    fn a_stored_loop_ends_the_walk() {
        let (graph, id) = graph();
        assert_eq!(graph.ancestors(id("Loop A")), [id("Loop B")]);
    }

    #[test]
    fn missing_parents_stop_at_the_nearest_held_one() {
        let (graph, id) = graph();
        let nothing = HashSet::new();
        assert_eq!(
            graph.missing_parents(id("Express"), &nothing),
            [id("JavaScript"), id("Node.js")]
        );
        let js = HashSet::from([id("JavaScript")]);
        assert_eq!(graph.missing_parents(id("Express"), &js), [id("Node.js")]);
        let node = HashSet::from([id("Node.js")]);
        assert_eq!(graph.missing_parents(id("Express"), &node), []);
    }

    #[test]
    fn descendants_and_children_are_found_at_any_depth() {
        let (graph, id) = graph();
        let held = [id("TypeScript"), id("Angular"), id("Git"), id("Express")];
        assert_eq!(
            graph.descendants_in(id("JavaScript"), &held),
            [id("TypeScript"), id("Angular"), id("Express")]
        );
        assert_eq!(
            graph.children(id("JavaScript")),
            [id("Node.js"), id("TypeScript")]
        );
        assert_eq!(graph.sorted()[0].name, "Angular");
    }

    #[test]
    fn categories_follow_kind_name_and_parent() {
        let (graph, id) = graph();
        let category = |name| graph.category(id(name));
        assert_eq!(category("TypeScript"), Category::Language);
        assert_eq!(category("SQL"), Category::Database);
        assert_eq!(category("PostgreSQL"), Category::Database);
        assert_eq!(category("Terraform"), Category::DevOps);
        assert_eq!(
            category("Tailwind"),
            Category::Framework,
            "CSS is a language, so its child is not"
        );
        assert_eq!(
            category("Express"),
            Category::Runtime,
            "a child takes a named parent's category"
        );
        assert_eq!(category("Git"), Category::Tooling);
        assert_eq!(category("My tool"), Category::Custom);
        assert_eq!(category("Cargo"), Category::Tooling);
        assert_eq!(category("Nope"), Category::Custom);
    }
}
