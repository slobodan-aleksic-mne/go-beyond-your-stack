//! DTOs for `…/quizzes/{quiz_id}/attempts` (route 55): the answers, and the API's score.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::domain::skill_quiz::QuizScore;

/// The answers (`QuizAnswers` in the client): question id → option id.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export)]
pub struct QuizAttemptCreate {
    /// One option per question.
    pub answers: HashMap<String, String>,
}

/// The score (`QuizResult` in the client): one level per right answer, at least 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct QuizAttempt {
    /// Right answers.
    pub correct: u32,
    /// Questions.
    pub total: u32,
    /// The level the score gives.
    pub suggested_level: u8,
    /// "3 of 5 right: your level is 3. …"
    pub text: String,
    /// Per question.
    pub items: Vec<QuizAttemptItem>,
}

/// One answer's result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct QuizAttemptItem {
    /// "q1".
    pub question_id: String,
    /// Whether it was right.
    pub correct: bool,
    /// The right option.
    pub right_option_id: String,
    /// Why it is right.
    pub explanation: String,
}

impl From<QuizScore> for QuizAttempt {
    fn from(s: QuizScore) -> Self {
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        Self {
            correct: count(s.correct),
            total: count(s.total),
            suggested_level: s.suggested_level,
            text: s.text,
            items: (s.items.into_iter())
                .map(|i| QuizAttemptItem {
                    question_id: i.question_id,
                    correct: i.correct,
                    right_option_id: i.right_option_id,
                    explanation: i.explanation,
                })
                .collect(),
        }
    }
}
