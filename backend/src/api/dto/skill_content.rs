//! DTOs for `/api/v1/users/{user_id}/skills/{skill_id}/contents` (route 51).

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::api::dto::path_progress_report::StepExercise;
use crate::domain::skill_content as content;

mod lesson;
mod parts;

pub use lesson::{ExplainAction, ExplainKind, LessonSection};
pub use parts::{ContentSource, SnippetPair, StepResource, StepTransfer};

/// A step's notes (`StepContent` in the client).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SkillContent {
    /// The step's skill.
    pub skill_id: Uuid,
    /// Why it is on the path.
    pub why: String,
    /// Why the template shows; null for the AI's notes.
    pub notice: Option<String>,
    /// How it builds on what the user knows.
    pub transfer: StepTransfer,
    /// What to build.
    pub exercise: StepExercise,
    /// Curated links.
    pub resources: Vec<StepResource>,
    /// "Finish the exercise, then mark it done to earn +80 XP."
    pub done_hint: String,
    /// The AI's longer lesson; null when the AI is off or fails.
    pub lesson: Option<Vec<LessonSection>>,
    /// The "explain more" actions; empty when the AI is off.
    pub explain: Vec<ExplainAction>,
}

/// A step's notes, as a list of one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SkillContentList {
    /// The notes.
    pub items: Vec<SkillContent>,
}

impl From<content::StepContent> for SkillContent {
    fn from(c: content::StepContent) -> Self {
        let t = c.transfer;
        Self {
            skill_id: c.skill_id.0,
            why: c.why,
            notice: c.notice,
            transfer: StepTransfer {
                title: t.title,
                source: t.source.into(),
                text: t.text,
                hint: t.hint,
                code: t.code.map(SnippetPair::from),
            },
            exercise: StepExercise {
                prompt: c.exercise.prompt,
                items: c.exercise.items,
            },
            resources: c.resources.into_iter().map(StepResource::from).collect(),
            done_hint: c.done_hint,
            lesson: (c.lesson).map(|l| l.into_iter().map(LessonSection::from).collect()),
            explain: c.explain.into_iter().map(ExplainAction::from).collect(),
        }
    }
}
