//! DTOs for `…/skills/{skill_id}/quizzes` (routes 53, 54): the AI's level quiz without its
//! answers, which stay in the API.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::api::dto::skill_content::ContentSource;
use crate::domain::skill_quiz::QuizSheet;

/// A level quiz (`Quiz` in the client).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SkillQuiz {
    /// The stored quiz's id.
    pub id: Uuid,
    /// The skill it tests.
    pub skill_id: Uuid,
    /// Always the AI's: without it there is no quiz.
    pub source: ContentSource,
    /// Five questions, each one level harder.
    pub questions: Vec<SkillQuizQuestion>,
}

/// One question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SkillQuizQuestion {
    /// "q1".
    pub id: String,
    /// 1 (basics) … 5 (expert).
    pub level: u8,
    /// The question.
    pub text: String,
    /// Its options, in this attempt's order.
    pub options: Vec<SkillQuizOption>,
}

/// One option; its id stays with its text whatever the order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SkillQuizOption {
    /// "q1-o2".
    pub id: String,
    /// The option.
    pub text: String,
}

/// The step's quiz as a list of one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct SkillQuizList {
    /// The quiz.
    pub items: Vec<SkillQuiz>,
}

/// `?attempt=`: 1 is the stored order; a retry moves the options.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct SkillQuizQuery {
    /// The attempt, from 1.
    pub attempt: Option<u32>,
}

impl From<QuizSheet> for SkillQuiz {
    fn from(q: QuizSheet) -> Self {
        Self {
            id: q.id.0,
            skill_id: q.skill.0,
            source: ContentSource::Ai,
            questions: (q.questions.into_iter())
                .map(|v| SkillQuizQuestion {
                    id: v.id,
                    level: v.level,
                    text: v.text,
                    options: (v.options.into_iter())
                        .map(|(id, text)| SkillQuizOption { id, text })
                        .collect(),
                })
                .collect(),
        }
    }
}
