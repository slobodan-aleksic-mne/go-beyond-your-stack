//! Scoring an attempt: the API checks every answer; the model never scores.

use super::{Answers, QuizQuestion, option_id, question_id};
use crate::domain::validation::FieldErrors;

/// One answer's result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuizItem {
    /// "q1".
    pub question_id: String,
    /// Whether the chosen option was right.
    pub correct: bool,
    /// The right option's id.
    pub right_option_id: String,
    /// Why it is right.
    pub explanation: String,
}

/// An attempt's result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuizScore {
    /// Right answers.
    pub correct: usize,
    /// Questions.
    pub total: usize,
    /// One level per right answer, at least 1.
    pub suggested_level: u8,
    /// "3 of 5 right: your level is 3. …"
    pub text: String,
    /// Per question.
    pub items: Vec<QuizItem>,
}

/// The score of `answers`; a field error unless every question has one of its own options.
pub fn score(questions: &[QuizQuestion], answers: &Answers) -> Result<QuizScore, FieldErrors> {
    let mut items = Vec::new();
    for (i, q) in questions.iter().enumerate() {
        let question_id = question_id(i);
        let prefix = format!("{question_id}-o");
        // "q1-o2" names option 2 of question 1; anything else is no option of it.
        let chosen = (answers.get(&question_id))
            .and_then(|c| c.strip_prefix(&prefix)?.parse::<usize>().ok())
            .filter(|j| *j < q.options.len());
        if chosen.is_none() {
            let mut errors = FieldErrors::default();
            errors.add("answers", "Answer every question first.");
            return Err(errors);
        }
        let right_option_id = option_id(i, q.answer);
        items.push(QuizItem {
            correct: chosen == Some(q.answer),
            question_id,
            right_option_id,
            explanation: q.explanation.clone(),
        });
    }
    let (correct, total) = (items.iter().filter(|i| i.correct).count(), items.len());
    let level = u8::try_from(correct.max(1)).unwrap_or(5);
    let text = if correct == total {
        format!("{correct} of {total} right: level {level}, expert.")
    } else {
        format!(
            "{correct} of {total} right: your level is {level}. Save it, or read the explanations and try again."
        )
    };
    Ok(QuizScore {
        correct,
        total,
        suggested_level: level,
        text,
        items,
    })
}
