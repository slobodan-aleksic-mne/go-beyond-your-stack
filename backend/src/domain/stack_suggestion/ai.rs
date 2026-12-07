//! The AI's picks as the model returns them, checked: only stacks from the goal list (by key or
//! name), each once, at most three, each with a short reason.

use serde::Deserialize;

use super::{PICKS_MAX, StackPick};
use crate::domain::stack_catalog::{StackCatalog, StackChoice};

/// The longest reason.
const REASON_MAX: usize = 200;

/// One pick as the model names it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiStackPick {
    /// A goal stack's key or name.
    pub stack_id: String,
    /// Why it fits.
    pub reason: String,
}

/// The model's reply.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AiStackPicks {
    /// Its picks, best first.
    pub stacks: Vec<AiStackPick>,
}

impl AiStackPicks {
    /// The picks from `choices` (measured from home row `row`), or `None` when none is on the
    /// list or a kept one has no usable reason. Unknown stacks are dropped, never invented.
    #[must_use]
    pub fn checked(
        self,
        catalog: &StackCatalog,
        row: &str,
        choices: &[StackChoice],
    ) -> Option<Vec<StackPick>> {
        let mut picks: Vec<StackPick> = Vec::new();
        for pick in self.stacks {
            let id = pick.stack_id.trim();
            // A key first: "elixir" is Elixir / Phoenix, not the language goal named "Elixir".
            let found = (choices.iter().find(|c| c.value == id))
                .or_else(|| choices.iter().find(|c| c.label.eq_ignore_ascii_case(id)));
            let Some(choice) = found else { continue };
            if picks.len() == PICKS_MAX || picks.iter().any(|p| p.value == choice.value) {
                continue;
            }
            let reason = pick.reason.trim();
            if reason.is_empty() || reason.chars().count() > REASON_MAX {
                return None;
            }
            picks.push(StackPick::new(catalog, row, choice, reason.to_owned()));
        }
        (!picks.is_empty()).then_some(picks)
    }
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

    fn checked(picks: &[(&str, &str)]) -> Option<Vec<(String, String)>> {
        let choices = [
            choice("elixir-lang", "Elixir"),
            choice("elixir", "Elixir / Phoenix"),
            choice("go", "Go"),
            choice("rust", "Rust"),
        ];
        let stacks = (picks.iter())
            .map(|(id, reason)| AiStackPick {
                stack_id: (*id).into(),
                reason: (*reason).into(),
            })
            .collect();
        let picks = AiStackPicks { stacks }.checked(&StackCatalog::default(), "", &choices)?;
        Some(picks.into_iter().map(|p| (p.value, p.reason)).collect())
    }

    #[test]
    fn a_key_wins_over_a_name_and_names_ignore_case() {
        let picks = checked(&[("elixir", " Live. "), ("GO", "Fast.")]).unwrap();
        assert_eq!(
            picks,
            [
                ("elixir".into(), "Live.".into()),
                ("go".into(), "Fast.".into())
            ]
        );
    }

    #[test]
    fn reasons_are_counted_in_characters_and_extra_picks_are_ignored() {
        let max = "é".repeat(200);
        assert!(checked(&[("go", &max)]).is_some());
        assert_eq!(checked(&[("go", &"é".repeat(201))]), None);
        assert_eq!(
            checked(&[("go", " ")]),
            None,
            "a kept pick needs its reason"
        );
        let four = [
            ("go", "a"),
            ("rust", "b"),
            ("elixir", "c"),
            ("elixir-lang", ""),
        ];
        assert_eq!(checked(&four).unwrap().len(), 3, "the fourth is ignored");
        assert_eq!(checked(&[("cobol", "Old.")]), None, "nothing on the list");
    }
}
