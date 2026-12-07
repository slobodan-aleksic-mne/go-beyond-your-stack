//! What a skill is in the graph, and what a parent link means.

use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

use crate::domain::graph::Category;

/// A skill's place in the graph, from `seed/skill_kinds.json` (everything else is `Skill`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillKind {
    /// One of the 16 home languages (`STACK_TIERS.md`).
    Language,
    /// SQL, Node.js, .NET, CSS, AWS…: what its children build on.
    Platform,
    /// DevOps, QA, Design, AI…: only a category for its children.
    Group,
    /// Never suggested and never a home stack (JSON, jQuery).
    Minor,
    /// Any other skill (Django, Docker…).
    Skill,
}

/// An edge A → B: always "learn A before B".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationKind {
    /// Decides the order.
    Prerequisite,
    /// An effort discount.
    Related,
    /// A suggestion only.
    Category,
}

impl SkillKind {
    /// What the link from a parent of this kind to its child means: a language or a platform
    /// must be learned first; any other parent only sets the category.
    #[must_use]
    pub fn link_to_child(self) -> RelationKind {
        match self {
            Self::Language | Self::Platform => RelationKind::Prerequisite,
            Self::Group | Self::Minor | Self::Skill => RelationKind::Category,
        }
    }

    #[must_use]
    /// The text stored in `skills.kind`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Language => "language",
            Self::Platform => "platform",
            Self::Group => "group",
            Self::Minor => "minor",
            Self::Skill => "skill",
        }
    }
}

impl RelationKind {
    #[must_use]
    /// The text stored in `skill_relations.kind`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Prerequisite => "prerequisite",
            Self::Related => "related",
            Self::Category => "category",
        }
    }
}

/// Where a stored skill comes from (`skills.source`, and `skills.category` for a plan skill).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SkillSource {
    /// A `skills.json` row.
    Graph,
    /// A skill a user named.
    Custom,
    /// A language or framework the graph lacks (Rust, Axum), from `stack_plans.json`.
    Stack,
    /// A plan step the graph lacks ("Cargo", a capstone), with the plan's category.
    Plan(Category),
}

impl SkillSource {
    /// The text stored in `skills.source`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Graph => "graph",
            Self::Custom => "custom",
            Self::Stack => "stack",
            Self::Plan(_) => "plan",
        }
    }

    /// The stored pair back; an unknown source or plan category is an error.
    pub fn parse(source: &str, category: Option<&str>) -> Result<Self, UnknownSkillKind> {
        let unknown = || UnknownSkillKind(format!("{source}/{}", category.unwrap_or("")));
        match source {
            "graph" => Ok(Self::Graph),
            "custom" => Ok(Self::Custom),
            "stack" => Ok(Self::Stack),
            "plan" => category
                .and_then(Category::parse)
                .map(Self::Plan)
                .ok_or_else(unknown),
            _ => Err(unknown()),
        }
    }

    /// Whether skill searches offer it (plan steps are only reached through a plan).
    #[must_use]
    pub fn is_searchable(self) -> bool {
        !matches!(self, Self::Plan(_))
    }
}

#[derive(Debug, thiserror::Error)]
#[error("unknown skill kind: {0}")]
/// Text in `skills.kind` that no [`SkillKind`] has.
pub struct UnknownSkillKind(String);

impl FromStr for SkillKind {
    type Err = UnknownSkillKind;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "language" => Ok(Self::Language),
            "platform" => Ok(Self::Platform),
            "group" => Ok(Self::Group),
            "minor" => Ok(Self::Minor),
            "skill" => Ok(Self::Skill),
            other => Err(UnknownSkillKind(other.to_owned())),
        }
    }
}

impl fmt::Display for SkillKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_and_platforms_are_prerequisites_of_their_children() {
        assert_eq!(
            SkillKind::Language.link_to_child(),
            RelationKind::Prerequisite
        );
        assert_eq!(
            SkillKind::Platform.link_to_child(),
            RelationKind::Prerequisite
        );
        assert_eq!(SkillKind::Group.link_to_child(), RelationKind::Category);
        assert_eq!(SkillKind::Skill.link_to_child(), RelationKind::Category);
    }

    #[test]
    fn kinds_round_trip_through_text() {
        for kind in [
            SkillKind::Language,
            SkillKind::Platform,
            SkillKind::Group,
            SkillKind::Minor,
            SkillKind::Skill,
        ] {
            assert_eq!(kind.as_str().parse::<SkillKind>().ok(), Some(kind));
            assert_eq!(kind.to_string(), kind.as_str());
        }
        let unknown = "framework".parse::<SkillKind>().unwrap_err();
        assert_eq!(unknown.to_string(), "unknown skill kind: framework");
    }

    #[test]
    fn sources_round_trip_through_their_stored_text() {
        let plan = SkillSource::Plan(Category::Testing);
        for (source, category) in [
            (SkillSource::Graph, None),
            (SkillSource::Custom, None),
            (SkillSource::Stack, None),
            (plan, Some("Testing")),
        ] {
            assert_eq!(
                SkillSource::parse(source.as_str(), category).ok(),
                Some(source)
            );
        }
        assert!(SkillSource::parse("plan", None).is_err());
        assert!(SkillSource::parse("plan", Some("Nope")).is_err());
        let unknown = SkillSource::parse("ai", None).unwrap_err();
        assert_eq!(unknown.to_string(), "unknown skill kind: ai/");
        assert!(SkillSource::Stack.is_searchable() && !plan.is_searchable());
    }

    #[test]
    fn relation_kinds_have_their_stored_text() {
        assert_eq!(RelationKind::Prerequisite.as_str(), "prerequisite");
        assert_eq!(RelationKind::Related.as_str(), "related");
        assert_eq!(RelationKind::Category.as_str(), "category");
    }
}
