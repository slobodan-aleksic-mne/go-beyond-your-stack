//! The two seed files' view of a skill: a row of `skills.json` as it is, and the kinds and
//! corrections `skill_kinds.json` adds.

use serde::Deserialize;

use crate::domain::SkillKind;

/// One row of `skills.json`, as the file has it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GraphRow {
    /// The graph id (provenance only; the app uses the v5 [`SkillId`]).
    pub id: i32,
    /// The skill's display name, unique ignoring case.
    pub name: String,
    /// The parent's graph id, as the file has it.
    pub parent_id: Option<i32>,
}

/// The kinds and corrections from `skill_kinds.json`, by skill name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SkillKinds {
    /// The graph skill of each home stack row that has one (Python, Golang, C#…).
    pub languages: Vec<String>,
    /// What children build on (SQL, Node.js, .NET…).
    pub platforms: Vec<String>,
    /// Categories only (DevOps, QA…).
    pub groups: Vec<String>,
    /// Never suggested or offered as a home stack (JSON, jQuery).
    pub minor: Vec<String>,
    /// `(parent, child)` links that `skills.json` has the wrong way round (Android, Kotlin).
    pub reversed: Vec<(String, String)>,
}

impl SkillKinds {
    /// A skill's kind; a name the file does not list is a plain `Skill`.
    #[must_use]
    pub fn kind_of(&self, name: &str) -> SkillKind {
        let listed = |names: &[String]| names.iter().any(|listed| listed == name);
        if listed(&self.languages) {
            SkillKind::Language
        } else if listed(&self.platforms) {
            SkillKind::Platform
        } else if listed(&self.groups) {
            SkillKind::Group
        } else if listed(&self.minor) {
            SkillKind::Minor
        } else {
            SkillKind::Skill
        }
    }

    /// Every skill name the file mentions, to check each one exists in the graph.
    pub(super) fn names(&self) -> impl Iterator<Item = &String> {
        let reversed = self
            .reversed
            .iter()
            .flat_map(|(parent, child)| [parent, child]);
        let listed = [&self.languages, &self.platforms, &self.groups, &self.minor];
        listed.into_iter().flatten().chain(reversed)
    }
}
