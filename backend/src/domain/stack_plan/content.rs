//! What a plan step teaches beyond its name: carry-over notes, code comparisons, the exercise
//! and curated links. Fixed text from the seed; the model never writes code or URLs.

use serde::Deserialize;

use super::unresolved;
use crate::domain::SkillId;

/// A code sample in a carry-over note.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CodeSample {
    /// "Django ORM".
    pub label: String,
    /// The fixed snippet (never written by the model).
    pub code: String,
}

/// The same small task in a home skill and in the new one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CodePair {
    /// In the skill the user knows.
    pub from: CodeSample,
    /// In the skill to learn.
    pub to: CodeSample,
}

/// What carries over from a home skill.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Carry {
    /// "Django ORM".
    pub from: String,
    /// "Ecto".
    pub to: String,
    /// What maps over and what is new.
    pub text: String,
}

/// A curated link (video, docs or guide).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Resource {
    /// "video", "docs" or "guide".
    pub kind: String,
    /// Its title.
    pub title: String,
    /// Its address (curated, never invented).
    pub url: String,
}

/// A step's exercise: the prompt and the checklist that unlocks "Mark as done".
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Exercise {
    /// What to build.
    pub prompt: String,
    /// The checks, at most ten.
    pub items: Vec<String>,
}

/// The plan's last step: one project that uses every core skill.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Capstone {
    /// Its id inside the plan.
    pub id: String,
    /// "Build the Phoenix API".
    pub name: String,
    /// Why it is there.
    pub why: String,
    /// What to ship.
    pub exercise: String,
    /// The checks.
    pub items: Vec<String>,
    /// Curated links.
    pub resources: Vec<Resource>,
    /// Its plan skill, set by the catalog.
    #[serde(skip_deserializing, default = "unresolved")]
    pub skill_id: SkillId,
}

/// The badge for the one truly new idea.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PlanBadge {
    /// Its id.
    pub id: String,
    /// "Into the BEAM".
    pub title: String,
    /// How it is earned.
    pub description: String,
}

/// A skill the user can add to the plan's gap.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PlanExtra {
    /// Its id inside the plan.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Study hours.
    pub hours: u16,
    /// One curated link.
    pub resource: Option<Resource>,
    /// The stored skill it is, by name; otherwise a plan skill.
    pub skill: Option<String>,
    /// The stored skill it is, set by the catalog.
    #[serde(skip_deserializing, default = "unresolved")]
    pub skill_id: SkillId,
}

/// A plan skill the user already has, with what it needed among the plan's skills.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownSkill {
    /// Its plan id.
    pub id: String,
    /// The skill.
    pub skill_id: SkillId,
    /// Its short name.
    pub name: String,
    /// Plan ids it needed that the user has too.
    pub needs: Vec<String>,
}
