//! What the stack dropdowns and the home stack card show, before the API's DTOs.

use crate::domain::SkillId;

/// One row of a rich stack dropdown (home stacks and goal stacks).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackChoice {
    /// What is sent back: the chain label, or a goal key.
    pub value: String,
    /// "Python / Django".
    pub label: String,
    /// What it is.
    pub description: String,
    /// The line under it.
    pub detail: String,
    /// The short text on the right ("Language", "Far · 35% head start").
    pub hint: Option<String>,
    /// 0 for a language, 1 for a framework under it, and so on.
    pub depth: usize,
}

/// The chosen home stack's card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomeStackCard {
    /// "Python / Django".
    pub label: String,
    /// "Language" or "Framework on Python".
    pub kind: String,
    /// What it means for the goals.
    pub description: String,
    /// "Close: … · Medium: … · Far: …".
    pub summary: String,
    /// Its skills, language first, each starting at one year and level 3.
    pub skills: Vec<(SkillId, String)>,
}
