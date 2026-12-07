//! The parts of a step's notes: the transfer note with its code comparison, the links, and the
//! AI's lesson and explain actions.

use serde::Serialize;
use ts_rs::TS;

use crate::domain::skill_content::{self as content, Link};
use crate::domain::stack_plan::{CodePair, CodeSample};

/// Who wrote a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum ContentSource {
    /// The AI.
    Ai,
    /// The fixed template.
    Template,
}

impl From<content::ContentSource> for ContentSource {
    fn from(source: content::ContentSource) -> Self {
        match source {
            content::ContentSource::Ai => Self::Ai,
            content::ContentSource::Template => Self::Template,
        }
    }
}

/// A code sample (`CodeSample` in the client).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Snippet {
    /// "Django · what you know".
    pub label: String,
    /// The fixed code.
    pub code: String,
}

/// The same small thing in a skill the user knows and the new one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SnippetPair {
    /// What the user knows.
    pub from: Snippet,
    /// The new skill.
    pub to: Snippet,
}

impl From<CodeSample> for Snippet {
    fn from(s: CodeSample) -> Self {
        Self {
            label: s.label,
            code: s.code,
        }
    }
}

impl From<CodePair> for SnippetPair {
    fn from(p: CodePair) -> Self {
        Self {
            from: p.from.into(),
            to: p.to.into(),
        }
    }
}

/// How a step builds on what the user knows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct StepTransfer {
    /// "Coming from Django".
    pub title: String,
    /// Who wrote it.
    pub source: ContentSource,
    /// The note.
    pub text: String,
    /// Its first sentence.
    pub hint: String,
    /// The code comparison.
    pub code: Option<SnippetPair>,
}

/// A curated link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct StepResource {
    /// "video", "docs" or "guide".
    pub kind: String,
    /// "Docs · hexdocs.pm".
    pub meta: String,
    /// Its title.
    pub title: String,
    /// Its address.
    pub url: String,
}

impl From<Link> for StepResource {
    fn from(Link { resource, meta }: Link) -> Self {
        Self {
            kind: resource.kind,
            meta,
            title: resource.title,
            url: resource.url,
        }
    }
}

/// One section of the AI's lesson.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LessonSection {
    /// Its heading.
    pub title: String,
    /// Its text.
    pub text: String,
}

/// A fixed "explain more" action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ExplainAction {
    /// "home", "example" or "mistakes".
    pub kind: String,
    /// "Explain it through Python".
    pub label: String,
}
