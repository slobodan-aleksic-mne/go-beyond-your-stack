//! Stack suggestions for a project (route 8): up to three goal stacks with a reason each, from
//! the AI (checked against the goal list) or, labelled, from the words of the description
//! matched in the skill graph. Every other goal stack is listed after them.

mod ai;
mod keywords;

pub use ai::{AiStackPick, AiStackPicks};
pub use keywords::keyword_picks;

use super::StackDistance;
use super::stack_catalog::{StackCatalog, StackChoice};

/// The label on the keyword match.
pub const NOTICE: &str = "AI unavailable. These stacks were matched to the words in your \
description by the skill graph.";
/// The most stacks suggested.
pub const PICKS_MAX: usize = 3;

/// Who picked the stacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuggestionSource {
    /// The AI, checked against the goal list.
    Ai,
    /// The keyword match.
    Fallback,
}

impl SuggestionSource {
    /// The text stored in `user_gap_items.source`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ai => "ai",
            Self::Fallback => "fallback",
        }
    }
}

/// One suggested stack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackPick {
    /// The goal stack's key, as the goal list sends it.
    pub value: String,
    /// "Elixir / Phoenix".
    pub label: String,
    /// From the home stack; `None` without one.
    pub distance: Option<StackDistance>,
    /// Why it fits the project.
    pub reason: String,
}

impl StackPick {
    /// `choice` with its distance from home row `row`, picked for `reason`.
    #[must_use]
    pub fn new(catalog: &StackCatalog, row: &str, choice: &StackChoice, reason: String) -> Self {
        Self {
            value: choice.value.clone(),
            label: choice.label.clone(),
            distance: catalog.distance(row, &choice.value),
            reason,
        }
    }
}

/// The answer: the picks, best first, and every other goal stack as (key, label).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackSuggestions {
    /// Who picked them.
    pub source: SuggestionSource,
    /// The picks, best first.
    pub picks: Vec<StackPick>,
    /// The other goal stacks, in the goal list's order.
    pub others: Vec<(String, String)>,
}

impl StackSuggestions {
    /// The picks, with every goal stack in `choices` they leave out as the others.
    #[must_use]
    pub fn new(source: SuggestionSource, picks: Vec<StackPick>, choices: &[StackChoice]) -> Self {
        let others = (choices.iter())
            .filter(|c| !picks.iter().any(|p| p.value == c.value))
            .map(|c| (c.value.clone(), c.label.clone()))
            .collect();
        Self {
            source,
            picks,
            others,
        }
    }

    /// The label shown when the keyword match answered.
    #[must_use]
    pub fn notice(&self) -> Option<&'static str> {
        (self.source == SuggestionSource::Fallback).then_some(NOTICE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(value: &str) -> StackChoice {
        StackChoice {
            value: value.into(),
            label: value.to_uppercase(),
            description: String::new(),
            detail: String::new(),
            hint: None,
            depth: 0,
        }
    }

    #[test]
    fn the_others_are_every_stack_not_picked_and_only_the_fallback_has_a_notice() {
        let choices = [choice("go"), choice("rust")];
        let pick = StackPick::new(&StackCatalog::default(), "", &choices[0], "Fast.".into());
        let ai = StackSuggestions::new(SuggestionSource::Ai, vec![pick], &choices);
        assert_eq!(ai.others, [("rust".to_owned(), "RUST".to_owned())]);
        assert_eq!(ai.notice(), None);
        let fallback = StackSuggestions::new(SuggestionSource::Fallback, Vec::new(), &choices);
        assert_eq!(
            (fallback.others.len(), fallback.notice()),
            (2, Some(NOTICE))
        );
    }
}
