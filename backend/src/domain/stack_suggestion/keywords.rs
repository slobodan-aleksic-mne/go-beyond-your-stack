//! The fallback: the description's words matched to each goal stack's name and the skills of
//! its plan. Skills most plans share (Git, Docker) say nothing about a stack and are skipped.
//! A stack named by an everyday word ("go", "express") matches only when written as its name
//! ("Go"). Nothing matched: the stacks nearest the home stack, or the first ones without one.

use std::collections::HashMap;

use super::{PICKS_MAX, StackPick};
use crate::domain::stack_catalog::{StackCatalog, StackChoice};

/// A skill in more plans than this is too common to point at one stack.
const COMMON: usize = 4;
/// How many nearest stacks are offered when no word matched.
const NEAREST: usize = 2;
/// Stack names that are also everyday English words (lowercase).
const EVERYDAY: [&str; 8] = [
    "go", "rust", "swift", "dart", "spring", "express", "rails", "flask",
];

/// Whether `word` appears in `text` as a whole word (an empty word never does).
fn has_word(text: &str, word: &str) -> bool {
    let edge = |c: Option<char>| !c.is_some_and(char::is_alphanumeric);
    !word.is_empty()
        && text.match_indices(word).any(|(at, _)| {
            edge(text[..at].chars().next_back()) && edge(text[at + word.len()..].chars().next())
        })
}

/// Up to three goal stacks from `choices` for `description`, measured from home row `row`
/// (empty: no home stack).
#[must_use]
pub fn keyword_picks(
    catalog: &StackCatalog,
    row: &str,
    description: &str,
    choices: &[StackChoice],
) -> Vec<StackPick> {
    let text = description.to_lowercase();
    let skills = |c: &StackChoice| -> Vec<String> {
        let plan = catalog.plans.get(&c.value);
        (plan.into_iter().flat_map(|p| &p.skills))
            .map(|s| s.short.to_lowercase())
            .collect()
    };
    let mut plans_with: HashMap<String, usize> = HashMap::new();
    for name in choices.iter().flat_map(skills) {
        *plans_with.entry(name).or_default() += 1;
    }
    let mut hits: Vec<(usize, &StackChoice, String)> = Vec::new();
    for choice in choices {
        let named = (choice.label.split(" / "))
            .find(|part| {
                let lower = part.to_lowercase();
                has_word(&text, &lower)
                    && (!EVERYDAY.contains(&lower.as_str()) || has_word(description, part))
            })
            .map(|part| format!("Matches “{part}” (its name)."));
        let in_plan: Vec<String> = (skills(choice).into_iter())
            .filter(|s| plans_with.get(s).is_some_and(|n| *n <= COMMON) && has_word(&text, s))
            .collect();
        let score = usize::from(named.is_some()) * 2 + in_plan.len();
        let skill = (catalog.plans.get(&choice.value).into_iter())
            .flat_map(|p| &p.skills)
            .find(|s| in_plan.first() == Some(&s.short.to_lowercase()));
        let reason = named
            .or_else(|| skill.map(|s| format!("Matches “{}” (a skill in its plan).", s.short)));
        if let Some(reason) = reason {
            hits.push((score, choice, reason));
        }
    }
    // Best match first; the goal list's order (nearest first) breaks ties.
    hits.sort_by_key(|(score, _, _)| std::cmp::Reverse(*score));
    if hits.is_empty() {
        let reason = if row.is_empty() {
            "A common starting point in the skill graph."
        } else {
            "Closest to your home stack in the skill graph."
        };
        return (choices.iter().take(NEAREST))
            .map(|c| StackPick::new(catalog, row, c, reason.to_owned()))
            .collect();
    }
    (hits.into_iter().take(PICKS_MAX))
        .map(|(_, c, reason)| StackPick::new(catalog, row, c, reason))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(value: &str, label: &str) -> StackChoice {
        StackChoice {
            value: value.into(),
            label: label.into(),
            description: String::new(),
            detail: String::new(),
            hint: None,
            depth: 0,
        }
    }

    fn reasons(description: &str, row: &str) -> Vec<(String, String)> {
        let choices = [
            choice("go", "Go"),
            choice("node", "JavaScript / Node.js / Express"),
            choice("elixir", "Elixir / Phoenix"),
        ];
        let picks = keyword_picks(&StackCatalog::default(), row, description, &choices);
        picks.into_iter().map(|p| (p.value, p.reason)).collect()
    }

    #[test]
    fn an_everyday_word_matches_only_as_the_stacks_name() {
        let live = reasons("Ready to go live with an express rollout", "");
        // No stack is named, and without a home stack nothing is "closest".
        assert_eq!(live[0].1, "A common starting point in the skill graph.");
        let named = reasons("An API in Go, then a PHOENIX app", "Python");
        assert_eq!(
            named,
            [
                ("go".into(), "Matches “Go” (its name).".into()),
                ("elixir".into(), "Matches “Phoenix” (its name).".into())
            ]
        );
        assert_eq!(
            reasons("nothing here", "Python")[1].1,
            "Closest to your home stack in the skill graph."
        );
    }

    #[test]
    fn non_ascii_text_and_empty_words_are_safe() {
        assert!(has_word("café phoenix", "phoenix"));
        assert!(!has_word("straßego", "go"));
        assert!(has_word("i̇stanbul go", "go"));
        assert!(!has_word("anything", ""));
    }

    #[test]
    fn only_whole_words_match() {
        assert!(has_word("a phoenix app", "phoenix"));
        assert!(has_word("built with c#, fast", "c#"));
        assert!(!has_word("a good idea", "go"));
        assert!(has_word("go", "go"));
        assert!(!has_word("cargo", "go"));
    }
}
