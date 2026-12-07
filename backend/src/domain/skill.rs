//! What a skill is in the graph, and what a parent link means.

use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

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
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Prerequisite => "prerequisite",
            Self::Related => "related",
            Self::Category => "category",
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("unknown skill kind: {0}")]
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
        ] {
            assert_eq!(kind.as_str().parse::<SkillKind>().ok(), Some(kind));
        }
        assert!("framework".parse::<SkillKind>().is_err());
    }
}
