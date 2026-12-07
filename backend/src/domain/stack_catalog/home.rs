//! The home stack list (route 3) and the chosen home stack's card (route 4). Older saved
//! values ("Node.js / Express", "C# (.NET)") read as the chain they mean.

use super::choice::{HomeStackCard, StackChoice};
use super::{StackCatalog, StackChain};
use crate::domain::StackDistance;

/// Older labels that are not a chain, as the chain they mean.
const LEGACY: [(&str, &str); 4] = [
    ("Node.js / Express", "JavaScript / Node.js / Express.js"),
    ("Ruby / Rails", "Ruby"),
    ("Java / Spring", "Java / Spring Boot"),
    ("C# / ASP.NET", "C# / ASP.NET Core"),
];

impl StackCatalog {
    /// The chain a stored home stack means: its label, a label without the language's parents
    /// ("TypeScript / Angular"), an older label, or a tiers row ("C# (.NET)").
    #[must_use]
    pub fn home_chain(&self, raw: &str) -> Option<&StackChain> {
        let v = raw.trim();
        let legacy = LEGACY
            .iter()
            .find(|(old, _)| *old == v)
            .map(|(_, new)| *new);
        let row_root = self
            .chains
            .iter()
            .find(|c| c.row == v && c.ids.last() == self.row_language(v));
        let v = legacy.unwrap_or(v);
        let exact = self.chains.iter().find(|c| c.label == v);
        let tail = format!(" / {v}");
        let short = self
            .chains
            .iter()
            .find(|c| !v.is_empty() && c.label.ends_with(&tail));
        exact.or(short).or(row_root)
    }

    /// Every home stack, each language followed by its frameworks one level in.
    #[must_use]
    pub fn home_choices(&self) -> Vec<StackChoice> {
        self.chains
            .iter()
            .map(|c| {
                let parent = c.names.len().checked_sub(2).map(|i| &c.names[i]);
                let tier = |d| self.tier_text(&c.row, d);
                StackChoice {
                    value: c.label.clone(),
                    label: c.label.clone(),
                    description: match parent {
                        Some(p) => {
                            format!("Builds on {p}; distance is measured from {}.", c.names[0])
                        }
                        None => format!(
                            "Close to {} · far from {}",
                            tier(StackDistance::Close),
                            tier(StackDistance::Far)
                        ),
                    },
                    detail: match parent {
                        Some(_) => c.names.join(" → "),
                        None => format!("Medium: {}", tier(StackDistance::Medium)),
                    },
                    hint: parent.is_none().then(|| "Language".to_owned()),
                    depth: c.names.len() - 1,
                }
            })
            .collect()
    }

    /// The card of the home stack `raw` means, if any.
    #[must_use]
    pub fn home_card(&self, raw: &str) -> Option<HomeStackCard> {
        let chain = self.home_chain(raw)?;
        let names = &chain.names;
        let root = &names[0];
        let parent = names.len().checked_sub(2).map(|i| &names[i]);
        let summary = StackDistance::ALL
            .map(|d| format!("{}: {}", d.label(), self.tier_text(&chain.row, d)))
            .join(" · ");
        Some(HomeStackCard {
            label: chain.label.clone(),
            kind: parent.map_or_else(|| "Language".to_owned(), |p| format!("Framework on {p}")),
            description: match parent {
                Some(_) => format!(
                    "You know {} on {root}. Every goal is measured from {root}; the framework carries over to goals with similar ones.",
                    names[1..].join(" and ")
                ),
                None => format!("The language you know best. Every goal is measured from {root}."),
            },
            summary,
            skills: chain
                .ids
                .iter()
                .copied()
                .zip(names.iter().cloned())
                .collect(),
        })
    }
}
