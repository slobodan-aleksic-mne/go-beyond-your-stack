//! What roles and projects share: their skill links (a child brings its parents), how the links
//! join the profile (a level or years never go down), and the links as Experience shows them.

use std::collections::HashSet;

use crate::domain::graph::SkillGraph;
use crate::domain::{FieldErrors, SkillId, UserSkill, UserSkillInput};

/// A skill a role or project used, at the level the user picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillLink {
    /// The skill.
    pub skill_id: SkillId,
    /// 1 to 5: the profile gets at least this level.
    pub level: u8,
}

/// Records a message under `field` for more than `max` links or a level outside 1–5.
pub fn check_links(errors: &mut FieldErrors, field: &str, levels: &[u8], max: usize) {
    if levels.iter().any(|level| !(1..=5).contains(level)) {
        errors.add(field, "Pick a level from 1 to 5 for each skill.");
    }
    if levels.len() > max {
        errors.add(field, format!("Link at most {max} skills."));
    }
}

/// The links to store: each skill once, a child's missing ancestors right before it at the
/// child's level (Django → Python, Django).
#[must_use]
pub fn with_parents(graph: &SkillGraph, links: &[SkillLink]) -> Vec<SkillLink> {
    let mut have: HashSet<SkillId> = links.iter().map(|link| link.skill_id).collect();
    let mut out: Vec<SkillLink> = Vec::new();
    for link in links {
        for parent in graph.missing_parents(link.skill_id, &have) {
            have.insert(parent);
            out.push(SkillLink {
                skill_id: parent,
                level: link.level,
            });
        }
        match out.iter_mut().find(|done| done.skill_id == link.skill_id) {
            Some(done) => done.level = done.level.max(link.level),
            None => out.push(*link),
        }
    }
    out
}

/// The profile rows the links ask for, each skill once with the highest level and years among
/// the items that link it. `items` pairs each item's links with the years it gives.
#[must_use]
pub fn profile_rows(items: &[(&[SkillLink], u8)]) -> Vec<UserSkillInput> {
    let mut rows: Vec<UserSkillInput> = Vec::new();
    for &(links, years) in items {
        for link in links {
            match rows.iter_mut().find(|row| row.skill_id == link.skill_id) {
                Some(row) => {
                    row.level = row.level.max(link.level);
                    row.years = row.years.max(years);
                }
                None => rows.push(UserSkillInput {
                    skill_id: link.skill_id,
                    level: link.level,
                    years,
                }),
            }
        }
    }
    rows
}

/// What saving links changed on the profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SkillMerge {
    /// Skills that were not on the profile.
    pub added: usize,
    /// Skills whose level or years went up.
    pub updated: usize,
}

impl SkillMerge {
    /// "Backend Engineer added · 2 skills added to your profile, 1 updated"; `verb` is
    /// "added" or "saved".
    #[must_use]
    pub fn message(&self, what: &str, verb: &str) -> String {
        let mut parts = Vec::new();
        if self.added > 0 {
            let noun = if self.added == 1 { "skill" } else { "skills" };
            parts.push(format!("{} {noun} added to your profile", self.added));
        }
        if self.updated > 0 {
            parts.push(format!("{} updated", self.updated));
        }
        if parts.is_empty() {
            format!("{what} {verb}")
        } else {
            format!("{what} {verb} · {}", parts.join(", "))
        }
    }
}

/// A linked skill as Experience shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedSkill {
    /// The skill.
    pub skill_id: SkillId,
    /// Its name.
    pub name: String,
    /// How many of its ancestors are linked too (Django under Python is 1).
    pub depth: u8,
    /// The profile's level; `None` when the skill is not on the profile.
    pub level: Option<u8>,
    /// A learning path taught it.
    pub learned: bool,
}

/// `ids` as Experience shows them: parents before children (ordered by chain), each with the
/// profile's level and whether a path taught it (`learned`). Unknown ids are left out.
#[must_use]
#[allow(
    clippy::implicit_hasher,
    reason = "the learned ids come as the plain set"
)]
pub fn linked(
    graph: &SkillGraph,
    ids: &[SkillId],
    profile: &[UserSkill],
    learned: &HashSet<SkillId>,
) -> Vec<LinkedSkill> {
    let set: HashSet<SkillId> = ids.iter().copied().collect();
    let mut out: Vec<(String, LinkedSkill)> = ids
        .iter()
        .filter_map(|&id| {
            let node = graph.get(id)?;
            let above = graph.ancestors(id).into_iter().filter(|p| set.contains(p));
            let skill = LinkedSkill {
                skill_id: id,
                name: node.name.clone(),
                depth: u8::try_from(above.count()).unwrap_or(u8::MAX),
                level: profile.iter().find(|s| s.skill_id == id).map(|s| s.level),
                learned: learned.contains(&id),
            };
            Some((graph.chain_label(id).to_lowercase(), skill))
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out.into_iter().map(|(_, skill)| skill).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::graph::lookup::tests::graph;

    #[test]
    fn link_checks_name_the_level_first() {
        let mut errors = FieldErrors::default();
        check_links(&mut errors, "skills", &[1, 5], 2);
        assert!(errors.clone().finish().is_ok());
        check_links(&mut errors, "skills", &[1, 2, 3], 2);
        assert_eq!(errors.get("skills"), Some("Link at most 2 skills."));
        let mut errors = FieldErrors::default();
        check_links(&mut errors, "a", &[0, 2, 6], 1);
        assert_eq!(
            errors.get("a"),
            Some("Pick a level from 1 to 5 for each skill.")
        );
    }

    #[test]
    fn a_child_brings_its_missing_parents_once() {
        let (graph, id) = graph();
        let link = |name, level| SkillLink {
            skill_id: id(name),
            level,
        };
        let links = [
            link("Angular", 3),
            link("TypeScript", 4),
            link("Express", 2),
        ];
        let stored: Vec<_> = with_parents(&graph, &links)
            .into_iter()
            .map(|l| (l.skill_id, l.level))
            .collect();
        let expected = [
            (id("Angular"), 3),
            (id("JavaScript"), 4),
            (id("TypeScript"), 4),
            (id("Node.js"), 2),
            (id("Express"), 2),
        ];
        assert_eq!(stored, expected);
        let git = with_parents(&graph, &[link("Git", 1), link("Git", 2)]);
        assert_eq!((git.len(), git[0].level), (1, 2));
    }

    #[test]
    fn profile_rows_keep_the_highest_level_and_years() {
        let (_, id) = graph();
        let a = [SkillLink {
            skill_id: id("Git"),
            level: 2,
        }];
        let b = [
            SkillLink {
                skill_id: id("Git"),
                level: 4,
            },
            SkillLink {
                skill_id: id("SQL"),
                level: 1,
            },
        ];
        let rows = profile_rows(&[(&a, 7), (&b, 3)]);
        assert_eq!((rows[0].level, rows[0].years), (4, 7));
        assert_eq!((rows[1].skill_id, rows[1].years), (id("SQL"), 3));
    }

    #[test]
    fn messages_say_what_changed() {
        let merge = |added, updated| SkillMerge { added, updated };
        assert_eq!(
            merge(0, 0).message("Ana's role", "added"),
            "Ana's role added"
        );
        assert_eq!(
            merge(2, 1).message("Backend Engineer", "added"),
            "Backend Engineer added · 2 skills added to your profile, 1 updated"
        );
        assert_eq!(
            merge(1, 0).message("Shop", "saved"),
            "Shop saved · 1 skill added to your profile"
        );
        assert_eq!(
            merge(0, 3).message("Shop", "saved"),
            "Shop saved · 3 updated"
        );
    }

    #[test]
    fn linked_skills_nest_under_their_linked_parents() {
        let (graph, id) = graph();
        let ids = [id("Angular"), id("Git"), id("JavaScript"), id("Nope")];
        let profile = [UserSkill {
            skill_id: id("Git"),
            name: "Git".into(),
            level: 4,
            years: 2,
        }];
        let shown = linked(&graph, &ids, &profile, &HashSet::from([id("Git")]));
        assert!(shown[0].learned && !shown[1].learned);
        let names: Vec<_> = shown
            .iter()
            .map(|s| (s.name.as_str(), s.depth, s.level))
            .collect();
        assert_eq!(
            names,
            [
                ("Git", 0, Some(4)),
                ("JavaScript", 0, None),
                ("Angular", 1, None)
            ]
        );
    }
}
