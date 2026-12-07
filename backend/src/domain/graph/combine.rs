//! Combines the two seed files into graph skills with corrected parents and one relation per
//! parent link: a language or platform parent is learned first, a group parent is a category.

use std::collections::{HashMap, HashSet};

use super::{GraphRow, SkillKinds};
use crate::domain::{RelationKind, SkillId, SkillKind};

/// A graph skill ready to store: its v5 id, kind and corrected parent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphSkill {
    /// `SkillId::from_graph_id(graph_id)`.
    pub id: SkillId,
    /// The id in `skills.json`.
    pub graph_id: i32,
    /// The display name.
    pub name: String,
    /// Its kind, from `skill_kinds.json`.
    pub kind: SkillKind,
    /// The parent as `skills.json` has it (provenance only).
    pub parent_graph_id: Option<i32>,
    /// The parent the app uses: existing, and corrected where the file is backwards.
    pub parent_id: Option<SkillId>,
}

/// An edge `from → to`: learn `from` before `to`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphRelation {
    /// The skill learned first.
    pub from: SkillId,
    /// The skill that builds on it.
    pub to: SkillId,
    /// Whether the edge decides the order or only sets the category.
    pub kind: RelationKind,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
/// The combined graph, ready for the seeder.
pub struct Graph {
    /// Every graph skill, in file order.
    pub skills: Vec<GraphSkill>,
    /// One relation per corrected parent link.
    pub relations: Vec<GraphRelation>,
    /// Graph ids whose `parent_id` is not in the file: stored with no parent, never a crash.
    pub dangling: Vec<i32>,
}

/// Seed data that contradicts itself. The files ship with the app, so this stops startup.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GraphError {
    #[error("skills.json has id {0} twice")]
    /// Two rows share an id.
    DuplicateId(i32),
    #[error("skill_kinds.json names {0}, which skills.json does not have")]
    /// A name in `skill_kinds.json` is not in `skills.json`.
    UnknownName(String),
    #[error("{0} is a parent in skills.json but has no kind in skill_kinds.json")]
    /// A parent has no kind, so its links would have no meaning.
    UnclassifiedParent(String),
}

/// Combines the two files into skills with corrected parents and one relation per parent link.
pub fn combine(rows: &[GraphRow], kinds: &SkillKinds) -> Result<Graph, GraphError> {
    let mut by_id = HashMap::new();
    for row in rows {
        if by_id.insert(row.id, row).is_some() {
            return Err(GraphError::DuplicateId(row.id));
        }
    }
    let names: HashSet<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    if let Some(unknown) = kinds.names().find(|name| !names.contains(name.as_str())) {
        return Err(GraphError::UnknownName(unknown.clone()));
    }
    let reversed: HashSet<(&str, &str)> = kinds
        .reversed
        .iter()
        .map(|(p, c)| (p.as_str(), c.as_str()))
        .collect();

    let mut graph = Graph::default();
    let mut parent_of: HashMap<i32, i32> = HashMap::new();
    for row in rows {
        let Some(parent_id) = row.parent_id else {
            continue;
        };
        let Some(parent) = by_id.get(&parent_id) else {
            graph.dangling.push(row.id);
            continue;
        };
        if kinds.kind_of(&parent.name) == SkillKind::Skill {
            return Err(GraphError::UnclassifiedParent(parent.name.clone()));
        }
        if reversed.contains(&(parent.name.as_str(), row.name.as_str())) {
            parent_of.insert(parent.id, row.id);
        } else {
            parent_of.entry(row.id).or_insert(parent.id);
        }
    }
    for row in rows {
        let parent = parent_of.get(&row.id).and_then(|id| by_id.get(id));
        let id = SkillId::from_graph_id(row.id);
        if let Some(parent) = parent {
            let kind = kinds.kind_of(&parent.name).link_to_child();
            let from = SkillId::from_graph_id(parent.id);
            graph.relations.push(GraphRelation { from, to: id, kind });
        }
        graph.skills.push(GraphSkill {
            id,
            graph_id: row.id,
            name: row.name.clone(),
            kind: kinds.kind_of(&row.name),
            parent_graph_id: row.parent_id,
            parent_id: parent.map(|parent| SkillId::from_graph_id(parent.id)),
        });
    }
    Ok(graph)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: i32, name: &str, parent_id: Option<i32>) -> GraphRow {
        GraphRow {
            id,
            name: name.into(),
            parent_id,
        }
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|&name| name.to_owned()).collect()
    }

    fn kinds() -> SkillKinds {
        SkillKinds {
            languages: names(&["Python", "Kotlin"]),
            platforms: names(&["Android"]),
            groups: names(&["DevOps"]),
            minor: names(&["JSON"]),
            reversed: vec![("Android".into(), "Kotlin".into())],
        }
    }

    fn rows() -> Vec<GraphRow> {
        vec![
            row(1, "Python", None),
            row(2, "Django", Some(1)),
            row(3, "Android", None),
            row(4, "Kotlin", Some(3)),
            row(5, "DevOps", None),
            row(6, "Docker", Some(5)),
            row(7, "JSON", None),
        ]
    }

    fn skill<'a>(graph: &'a Graph, name: &str) -> &'a GraphSkill {
        graph
            .skills
            .iter()
            .find(|skill| skill.name == name)
            .unwrap()
    }

    #[test]
    fn kinds_come_from_the_kinds_file() {
        let kinds = kinds();
        assert_eq!(kinds.kind_of("Python"), SkillKind::Language);
        assert_eq!(kinds.kind_of("Android"), SkillKind::Platform);
        assert_eq!(kinds.kind_of("DevOps"), SkillKind::Group);
        assert_eq!(kinds.kind_of("JSON"), SkillKind::Minor);
        assert_eq!(kinds.kind_of("Django"), SkillKind::Skill);
    }

    #[test]
    fn a_language_parent_is_a_prerequisite_and_a_group_parent_a_category() {
        let graph = combine(&rows(), &kinds()).unwrap();
        let django = skill(&graph, "Django");
        assert_eq!(django.parent_id, Some(SkillId::from_graph_id(1)));
        assert_eq!(django.kind, SkillKind::Skill);
        let docker = skill(&graph, "Docker");
        assert_eq!(docker.parent_id, Some(SkillId::from_graph_id(5)));
        let kind_to = |id: SkillId| graph.relations.iter().find(|r| r.to == id).unwrap().kind;
        assert_eq!(kind_to(django.id), RelationKind::Prerequisite);
        assert_eq!(kind_to(docker.id), RelationKind::Category);
        assert_eq!(graph.relations.len(), 3);
    }

    #[test]
    fn backwards_links_are_turned_round_and_keep_their_provenance() {
        let graph = combine(&rows(), &kinds()).unwrap();
        let kotlin = skill(&graph, "Kotlin");
        let android = skill(&graph, "Android");
        assert_eq!(kotlin.parent_id, None);
        assert_eq!(kotlin.parent_graph_id, Some(3));
        assert_eq!(android.parent_id, Some(kotlin.id));
        let link = graph.relations.iter().find(|r| r.to == android.id).unwrap();
        assert_eq!(
            (link.from, link.kind),
            (kotlin.id, RelationKind::Prerequisite)
        );
    }

    #[test]
    fn a_reversed_link_wins_over_the_parent_own_parent_in_any_order() {
        let mut kinds = kinds();
        kinds.groups.push("Mobile".into());
        let others = || {
            [
                row(1, "Python", None),
                row(5, "DevOps", None),
                row(7, "JSON", None),
            ]
        };
        let android_first = [
            row(8, "Mobile", None),
            row(3, "Android", Some(8)),
            row(4, "Kotlin", Some(3)),
        ];
        let kotlin_first = [
            row(4, "Kotlin", Some(3)),
            row(3, "Android", Some(8)),
            row(8, "Mobile", None),
        ];
        for chain in [android_first, kotlin_first] {
            let rows: Vec<GraphRow> = chain.into_iter().chain(others()).collect();
            let graph = combine(&rows, &kinds).unwrap();
            assert_eq!(
                skill(&graph, "Android").parent_id,
                Some(SkillId::from_graph_id(4))
            );
            assert_eq!(skill(&graph, "Kotlin").parent_id, None);
        }
    }

    #[test]
    fn a_missing_parent_is_stored_as_no_parent_and_reported() {
        let mut rows = rows();
        rows.push(row(9, "Flask", Some(99)));
        let graph = combine(&rows, &kinds()).unwrap();
        let flask = skill(&graph, "Flask");
        assert_eq!((flask.parent_id, flask.parent_graph_id), (None, Some(99)));
        assert_eq!(graph.dangling, vec![9]);
    }

    #[test]
    fn contradicting_files_are_errors() {
        let mut duplicate = rows();
        duplicate.push(row(2, "Flask", None));
        assert_eq!(
            combine(&duplicate, &kinds()),
            Err(GraphError::DuplicateId(2))
        );

        let mut unknown = kinds();
        unknown.platforms.push("Cobol".into());
        assert_eq!(
            combine(&rows(), &unknown),
            Err(GraphError::UnknownName("Cobol".into()))
        );

        let mut unclassified = rows();
        unclassified.push(row(10, "Pytest", Some(2)));
        assert_eq!(
            combine(&unclassified, &kinds()),
            Err(GraphError::UnclassifiedParent("Django".into()))
        );
        assert!(GraphError::DuplicateId(2).to_string().contains("twice"));
    }

    #[test]
    fn an_empty_graph_is_empty() {
        assert_eq!(combine(&[], &SkillKinds::default()), Ok(Graph::default()));
    }
}
