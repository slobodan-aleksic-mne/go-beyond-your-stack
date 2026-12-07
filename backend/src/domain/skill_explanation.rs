//! The AI's answer to one fixed "explain more" action on a step (through the home language,
//! another example, common mistakes): never free text, written once per step and kind, checked
//! and cached. Without the AI the action answers 503 with a plain reason.

use serde::{Deserialize, Serialize};

use crate::domain::skill_content::{ExplainAction, ExplainKind, explain_actions};

/// The longest answer.
const TEXT_MAX: usize = 1_500;

/// Shown when the user switched AI assistance off.
pub const OFF: &str =
    "AI assistance is off, so this part is not available. Everything else works as usual.";
/// Shown when the AI could not answer.
pub const UNAVAILABLE: &str =
    "The AI could not answer right now. The step's notes and exercise work as usual.";

/// The AI's answer, as the model returns it and the cache keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiAnswer {
    /// The explanation, plain text.
    pub text: String,
}

impl AiAnswer {
    /// The answer trimmed, or `None` when it is empty or too long.
    #[must_use]
    pub fn checked(self) -> Option<Self> {
        let text = self.text.trim().to_owned();
        (!text.is_empty() && text.chars().count() <= TEXT_MAX).then_some(Self { text })
    }
}

/// An answer as the step shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explanation {
    /// Which action.
    pub kind: ExplainKind,
    /// The action's label: "Explain it through Python".
    pub title: String,
    /// The answer.
    pub text: String,
}

/// The action `kind` on a step, for a user with home language `home`; `None` when the step
/// does not offer it (through the home language needs one).
#[must_use]
pub fn action(kind: ExplainKind, home: Option<&str>) -> Option<ExplainAction> {
    explain_actions(home).into_iter().find(|a| a.kind == kind)
}

/// `answer`, titled like `action`.
#[must_use]
pub fn answered(action: ExplainAction, answer: AiAnswer) -> Explanation {
    Explanation {
        kind: action.kind,
        title: action.label,
        text: answer.text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(text: &str) -> AiAnswer {
        AiAnswer { text: text.into() }
    }

    #[test]
    fn an_answer_is_trimmed_and_must_fit() {
        assert_eq!(
            answer(" Like Django. ").checked(),
            Some(answer("Like Django."))
        );
        assert_eq!(answer("  ").checked(), None);
        assert_eq!(answer(&"x".repeat(1_501)).checked(), None);
        assert!(answer(&"x".repeat(1_500)).checked().is_some());
    }

    #[test]
    fn an_answer_is_titled_like_its_action() {
        let home = action(ExplainKind::Home, Some("Python")).unwrap();
        let e = answered(home, answer("a"));
        assert_eq!(
            (e.kind, e.title.as_str(), e.text.as_str()),
            (ExplainKind::Home, "Explain it through Python", "a")
        );
        assert_eq!(action(ExplainKind::Home, None), None);
        assert!(action(ExplainKind::Mistakes, None).is_some());
    }
}
