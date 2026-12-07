//! The level quiz: five multiple-choice questions written once by the AI, each one level harder
//! (1 basics … 5 expert), checked and stored with their answers. The API scores an attempt: one
//! level per right answer, never below 1. A retry shows the same questions with the options
//! moved, so the right answer is never where it was the first time.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::domain::{SkillId, SkillQuizId};

mod score;

pub use score::{QuizItem, QuizScore, score};

/// Questions in a quiz.
pub const QUESTIONS: usize = 5;
/// The longest question or option text.
const TEXT_MAX: usize = 300;

/// The level dialog's offer when AI assistance is on.
pub const OFFER: &str = "Answer 5 questions written by the AI, each one level harder; your score sets your level from 1 to 5.";
/// Shown when the user switched AI assistance off.
pub const OFF: &str =
    "AI assistance is off, so the quiz is not available. Pick your level yourself.";
/// Shown when the AI could not write the quiz.
pub const UNAVAILABLE: &str = "The AI quiz is unavailable right now, so pick your level yourself.";

/// One question, as the AI writes it and the database stores it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuizQuestion {
    /// 1 (basics) … 5 (expert).
    pub level: u8,
    /// The question.
    pub question: String,
    /// Three or four options.
    pub options: Vec<String>,
    /// The index of the right option.
    pub answer: usize,
    /// Why it is right; shown after the attempt.
    pub explanation: String,
}

/// The AI's quiz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiQuiz {
    /// The questions, levels 1–5 in order.
    pub questions: Vec<QuizQuestion>,
}

impl AiQuiz {
    /// The quiz, or `None` when it breaks a rule: five questions with levels 1–5 in order,
    /// 3–4 distinct, non-empty options each, one valid answer, no overlong text.
    #[must_use]
    pub fn checked(self) -> Option<Self> {
        let fits = |t: &str| !t.trim().is_empty() && t.chars().count() <= TEXT_MAX;
        let ok = |(i, q): (usize, &QuizQuestion)| {
            let distinct = (q.options.iter())
                .enumerate()
                .all(|(j, o)| !q.options[..j].contains(o));
            usize::from(q.level) == i + 1
                && fits(&q.question)
                && (3..=4).contains(&q.options.len())
                && q.options.iter().all(|o| fits(o))
                && distinct
                && q.answer < q.options.len()
                && !q.explanation.trim().is_empty()
                && q.explanation.chars().count() <= TEXT_MAX * 2
        };
        (self.questions.len() == QUESTIONS && self.questions.iter().enumerate().all(ok))
            .then_some(self)
    }
}

/// A question as the user sees it: ids, no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuizView {
    /// "q1".
    pub id: String,
    /// 1–5.
    pub level: u8,
    /// The question.
    pub text: String,
    /// `(id, text)`: ids ("q1-o2") stay with their text, whatever the order.
    pub options: Vec<(String, String)>,
}

/// The id of question `i` (0-based): "q1".
fn question_id(i: usize) -> String {
    format!("q{}", i + 1)
}

/// The id of option `j` of question `i`: "q1-o2".
fn option_id(i: usize, j: usize) -> String {
    format!("q{}-o{j}", i + 1)
}

/// The questions for attempt `attempt` (1 is the stored order; later ones rotate every
/// question's options by a step that is never zero).
#[must_use]
pub fn view(questions: &[QuizQuestion], attempt: u32) -> Vec<QuizView> {
    (questions.iter().enumerate())
        .map(|(i, q)| {
            let mut options: Vec<(String, String)> = (q.options.iter().enumerate())
                .map(|(j, o)| (option_id(i, j), o.clone()))
                .collect();
            if attempt > 1 {
                let n = options.len();
                let turn = (attempt as usize + i - 2) % (n - 1) + 1;
                options.rotate_left(turn);
            }
            QuizView {
                id: question_id(i),
                level: q.level,
                text: q.question.clone(),
                options,
            }
        })
        .collect()
}

/// A quiz as one attempt shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuizSheet {
    /// The stored quiz's id.
    pub id: SkillQuizId,
    /// Its skill.
    pub skill: SkillId,
    /// The questions, options in this attempt's order.
    pub questions: Vec<QuizView>,
}

/// Quiz `id` of `skill` as attempt `attempt` shows it.
#[must_use]
pub fn sheet(id: SkillQuizId, skill: SkillId, quiz: &AiQuiz, attempt: u32) -> QuizSheet {
    QuizSheet {
        id,
        skill,
        questions: view(&quiz.questions, attempt),
    }
}

/// The answers by question id, as the client sends them.
pub type Answers = HashMap<String, String>;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A valid quiz: question i has three options and answer `i % 3`.
    pub(crate) fn quiz() -> AiQuiz {
        let q = |level: u8| QuizQuestion {
            level,
            question: format!("Question {level}?"),
            options: vec!["a".into(), "b".into(), "c".into()],
            answer: usize::from(level) % 3,
            explanation: format!("Because {level}."),
        };
        AiQuiz {
            questions: (1..=5).map(q).collect(),
        }
    }

    #[test]
    fn a_quiz_keeps_every_rule_or_is_dropped() {
        assert_eq!(quiz().checked(), Some(quiz()));
        let broken = |change: fn(&mut AiQuiz)| {
            let mut q = quiz();
            change(&mut q);
            q.checked()
        };
        assert_eq!(
            broken(|q| {
                q.questions.pop();
            }),
            None,
            "four questions"
        );
        assert_eq!(
            broken(|q| q.questions.swap(0, 1)),
            None,
            "levels out of order"
        );
        assert_eq!(
            broken(|q| q.questions[0].options.truncate(2)),
            None,
            "two options"
        );
        assert_eq!(
            broken(|q| q.questions[0].options.push("d".into())),
            Some({
                let mut q = quiz();
                q.questions[0].options.push("d".into());
                q
            }),
            "four options are fine"
        );
        assert_eq!(
            broken(|q| q.questions[0].options[1] = "a".into()),
            None,
            "twice"
        );
        assert_eq!(
            broken(|q| q.questions[0].options[1] = " ".into()),
            None,
            "empty"
        );
        assert_eq!(
            broken(|q| q.questions[0].answer = 3),
            None,
            "no such option"
        );
        assert_eq!(broken(|q| q.questions[0].question = "x".repeat(301)), None);
        assert_eq!(
            broken(|q| q.questions[0].explanation = "x".repeat(601)),
            None
        );
        assert_eq!(broken(|q| q.questions[0].explanation = " ".into()), None);
    }

    #[test]
    fn a_retry_moves_every_right_answer() {
        let first = view(&quiz().questions, 1);
        assert_eq!(
            (first[0].id.as_str(), first[0].options[0].0.as_str()),
            ("q1", "q1-o0")
        );
        for attempt in 2..6 {
            let again = view(&quiz().questions, attempt);
            for (i, q) in again.iter().enumerate() {
                let right = format!("q{}-o{}", i + 1, (i + 1) % 3);
                let at = |v: &QuizView| v.options.iter().position(|o| o.0 == right);
                assert_ne!(at(q), at(&first[i]), "attempt {attempt}, question {i}");
                assert_eq!(q.text, first[i].text);
            }
        }
    }

    #[test]
    fn one_level_per_right_answer_and_never_below_one() {
        let qs = quiz().questions;
        let answers = |right: usize| -> Answers {
            (0..5)
                .map(|i| {
                    let pick = if i < right { (i + 1) % 3 } else { (i + 2) % 3 };
                    (format!("q{}", i + 1), format!("q{}-o{pick}", i + 1))
                })
                .collect()
        };
        let all = score(&qs, &answers(5)).unwrap();
        assert_eq!((all.correct, all.suggested_level), (5, 5));
        assert!(all.text.ends_with("expert."));
        let three = score(&qs, &answers(3)).unwrap();
        assert_eq!((three.correct, three.suggested_level), (3, 3));
        assert!(three.text.contains("try again"));
        assert_eq!(three.items[0].right_option_id, "q1-o1");
        assert_eq!(three.items[4].explanation, "Because 5.");
        assert_eq!(score(&qs, &answers(0)).unwrap().suggested_level, 1);
        let mut missing = answers(5);
        missing.remove("q3");
        assert!(score(&qs, &missing).is_err());
        let mut foreign = answers(5);
        foreign.insert("q2".into(), "q1-o0".into());
        assert!(score(&qs, &foreign).is_err());
        let mut beyond = answers(5);
        beyond.insert("q2".into(), "q2-o9".into());
        assert!(score(&qs, &beyond).is_err(), "no such option");
    }
}
