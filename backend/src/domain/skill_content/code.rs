//! Code comparisons for steps with no hand-written pair (`seed/code_snippets.json`): a language
//! step shows one small task in the home language and the new one; a framework step shows a
//! /health feature in a framework the user knows next to the new one. Fixed text only.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::domain::stack_plan::{CodePair, CodeSample};

/// What a framework snippet is: a server answering /health, or a UI showing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SnippetKind {
    /// It answers the request.
    Server,
    /// It shows the answer.
    Ui,
}

impl SnippetKind {
    /// "server" or "UI".
    fn as_str(self) -> &'static str {
        match self {
            Self::Server => "server",
            Self::Ui => "UI",
        }
    }
}

/// One framework's /health feature.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FrameworkSnippet {
    /// Server or UI.
    pub kind: SnippetKind,
    /// The code.
    pub code: String,
}

/// `seed/code_snippets.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct CodeSnippets {
    /// The small task, by `STACK_TIERS` row.
    pub languages: BTreeMap<String, String>,
    /// The /health feature, by graph framework name.
    pub frameworks: BTreeMap<String, FrameworkSnippet>,
    /// Plan step ids that are a framework under another name ("laravel-routing" → "Laravel").
    pub aliases: BTreeMap<String, String>,
}

/// A language as a comparison side: its `STACK_TIERS` row and the name shown ("Go").
#[derive(Debug, Clone, Copy)]
pub struct LanguageSide<'a> {
    /// The row.
    pub row: &'a str,
    /// The label.
    pub label: &'a str,
}

impl CodeSnippets {
    /// The task in `home` and in `goal`; `None` when either has no snippet or they are one.
    #[must_use]
    pub fn language_pair(
        &self,
        home: LanguageSide<'_>,
        goal: LanguageSide<'_>,
    ) -> Option<CodePair> {
        if home.row == goal.row {
            return None;
        }
        let from = self.languages.get(home.row)?;
        let to = self.languages.get(goal.row)?;
        Some(CodePair {
            from: sample(format!("{} · what you know", home.label), from),
            to: sample(format!("{} · the same in the new language", goal.label), to),
        })
    }

    /// The framework a step is: its plan id's alias, else its name.
    fn framework<'a>(
        &'a self,
        step_id: &str,
        name: &'a str,
    ) -> Option<(&'a str, &'a FrameworkSnippet)> {
        let name = self.aliases.get(step_id).map_or(name, String::as_str);
        self.frameworks
            .get_key_value(name)
            .map(|(k, v)| (k.as_str(), v))
    }

    /// The /health feature in a framework from `known` (in order of preference, the same kind
    /// first) next to the step's; `None` when the step is no framework or none is known.
    /// Returns the known framework's name with the pair.
    #[must_use]
    pub fn framework_pair(
        &self,
        step_id: &str,
        name: &str,
        known: &[String],
    ) -> Option<(String, CodePair)> {
        let (to_name, to) = self.framework(step_id, name)?;
        let mine: Vec<(&str, &FrameworkSnippet)> = (known.iter())
            .filter(|k| k.as_str() != to_name)
            .filter_map(|k| self.frameworks.get_key_value(k.as_str()))
            .map(|(k, v)| (k.as_str(), v))
            .collect();
        let (from_name, from) = (mine.iter().find(|(_, s)| s.kind == to.kind))
            .or_else(|| mine.first())
            .copied()?;
        let side = if from.kind == to.kind {
            "the same in the new framework".to_owned()
        } else {
            format!("the {} side of it", to.kind.as_str())
        };
        let pair = CodePair {
            from: sample(format!("{from_name} · what you know"), &from.code),
            to: sample(format!("{to_name} · {side}"), &to.code),
        };
        Some((from_name.to_owned(), pair))
    }
}

/// A labelled snippet.
fn sample(label: String, code: &str) -> CodeSample {
    CodeSample {
        label,
        code: code.to_owned(),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Python and Rust; Django and Flask (servers), React.js (UI); "laravel-routing" → Flask.
    pub(crate) fn snippets() -> CodeSnippets {
        let fw = |kind, code: &str| FrameworkSnippet {
            kind,
            code: code.into(),
        };
        CodeSnippets {
            languages: [("Python".into(), "py".into()), ("Rust".into(), "rs".into())].into(),
            frameworks: [
                ("Django".into(), fw(SnippetKind::Server, "dj")),
                ("Flask".into(), fw(SnippetKind::Server, "fl")),
                ("React.js".into(), fw(SnippetKind::Ui, "re")),
            ]
            .into(),
            aliases: [("laravel-routing".into(), "Flask".into())].into(),
        }
    }

    fn side<'a>(row: &'a str, label: &'a str) -> LanguageSide<'a> {
        LanguageSide { row, label }
    }

    #[test]
    fn a_language_pair_needs_two_different_known_languages() {
        let s = snippets();
        let pair = s
            .language_pair(side("Python", "Python"), side("Rust", "Rust"))
            .unwrap();
        assert_eq!(pair.from.label, "Python · what you know");
        assert_eq!(
            (pair.from.code.as_str(), pair.to.code.as_str()),
            ("py", "rs")
        );
        assert_eq!(pair.to.label, "Rust · the same in the new language");
        assert_eq!(s.language_pair(side("Rust", "R"), side("Rust", "R")), None);
        assert_eq!(
            s.language_pair(side("Go", "Go"), side("Rust", "Rust")),
            None
        );
    }

    #[test]
    fn a_framework_pair_starts_from_a_known_one_of_the_same_kind() {
        let s = snippets();
        let known = ["React.js".to_owned(), "Django".to_owned()];
        let (from, pair) = s.framework_pair("flask", "Flask", &known).unwrap();
        assert_eq!(from, "Django", "a server for a server");
        assert_eq!(pair.to.label, "Flask · the same in the new framework");
        let only_ui = ["React.js".to_owned()];
        let (from, pair) = s
            .framework_pair("laravel-routing", "Laravel routing", &only_ui)
            .unwrap();
        assert_eq!(from, "React.js");
        assert_eq!(pair.to.label, "Flask · the server side of it");
        let servers = ["Django".to_owned()];
        let (_, ui) = s.framework_pair("react", "React.js", &servers).unwrap();
        assert_eq!(ui.to.label, "React.js · the UI side of it");
        assert_eq!(
            s.framework_pair("flask", "Flask", &["Flask".into()]),
            None,
            "not itself"
        );
        assert_eq!(
            s.framework_pair("ecto", "Ecto", &known),
            None,
            "no framework"
        );
    }
}
