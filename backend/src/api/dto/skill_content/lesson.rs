//! The AI's part of a step's notes: the lesson and the fixed "explain more" actions.

use serde::Serialize;
use ts_rs::TS;

use crate::domain::skill_content as content;

/// One section of the AI's lesson.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LessonSection {
    /// Its heading.
    pub title: String,
    /// Its text.
    pub text: String,
}

/// Which "explain more" action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum ExplainKind {
    /// Through the user's home language.
    Home,
    /// Another example.
    Example,
    /// Common mistakes.
    Mistakes,
}

impl From<content::ExplainKind> for ExplainKind {
    fn from(kind: content::ExplainKind) -> Self {
        match kind {
            content::ExplainKind::Home => Self::Home,
            content::ExplainKind::Example => Self::Example,
            content::ExplainKind::Mistakes => Self::Mistakes,
        }
    }
}

/// A fixed "explain more" action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ExplainAction {
    /// Which one.
    pub kind: ExplainKind,
    /// "Explain it through Python".
    pub label: String,
}

impl From<content::LessonSection> for LessonSection {
    fn from(s: content::LessonSection) -> Self {
        Self {
            title: s.title,
            text: s.text,
        }
    }
}

impl From<content::ExplainAction> for ExplainAction {
    fn from(a: content::ExplainAction) -> Self {
        Self {
            kind: a.kind.into(),
            label: a.label,
        }
    }
}
