//! DTOs for `…/skills/{skill_id}/explanations` (route 52): one fixed action, and the AI's
//! answer.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::api::dto::skill_content::{ContentSource, ExplainKind};
use crate::domain::skill_explanation::Explanation;

/// The action to answer (`{kind}` in the client). `kind` is read as text, not as an enum, so
/// an unknown kind gets the service's 422 with a field message ("Pick one of the explain
/// actions.") instead of the extractor's generic 400 for wrong JSON types.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export)]
pub struct SkillExplanationCreate {
    /// Which action: "home", "example" or "mistakes".
    #[ts(as = "ExplainKind")]
    pub kind: String,
}

/// The AI's answer (`ExplainAnswer` in the client).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SkillExplanation {
    /// Which action.
    pub kind: ExplainKind,
    /// The action's label: "Explain it through Python".
    pub title: String,
    /// The answer, plain text.
    pub text: String,
    /// Always the AI's: without it the route answers 503.
    pub source: ContentSource,
}

impl From<Explanation> for SkillExplanation {
    fn from(e: Explanation) -> Self {
        Self {
            kind: e.kind.into(),
            title: e.title,
            text: e.text,
            source: ContentSource::Ai,
        }
    }
}
