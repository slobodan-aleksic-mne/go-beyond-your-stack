//! Where each question's right answer is shown. Models tend to write it first, so the stored
//! order is never used: the place changes from question to question and with every quiz.

use super::QuizQuestion;

/// The place of each question's right answer, counted from the quiz's own start: with three or
/// four options, no place is right more than twice in five questions.
const PLACES: [usize; super::QUESTIONS] = [0, 2, 3, 1, 2];

/// The quiz's own start, from its texts: the same quiz always looks the same.
fn start(questions: &[QuizQuestion]) -> usize {
    (questions.iter().flat_map(|q| q.question.bytes())).fold(0, |sum, b| sum + usize::from(b))
}

/// For each question, how far its stored options turn right on attempt `attempt`. A retry adds
/// a step that is never zero, so the right answer is never where it was the first time.
pub fn turns(questions: &[QuizQuestion], attempt: u32) -> Vec<usize> {
    let start = start(questions);
    (questions.iter().zip(PLACES).enumerate())
        .map(|(i, (q, place))| {
            let n = q.options.len();
            let first = (start + place) % n + n - q.answer;
            let again = match attempt as usize {
                0 | 1 => 0,
                retry => (retry + i - 2) % (n - 1) + 1,
            };
            (first + again) % n
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::domain::skill_quiz::{AiQuiz, tests::quiz, view};

    /// Where the right answer of each question is shown first.
    fn places(quiz: &AiQuiz) -> Vec<usize> {
        (view(&quiz.questions, 1).iter().zip(&quiz.questions))
            .map(|(v, q)| {
                let right = &q.options[q.answer];
                v.options.iter().position(|o| o.1 == *right).unwrap()
            })
            .collect()
    }

    #[test]
    fn always_picking_one_place_gives_at_most_two_right_answers() {
        for options in [3, 4] {
            for answer in 0..options {
                for name in ["Ecto", "Go", "Rust", "PHP", "SQL"] {
                    let mut quiz = quiz();
                    for q in &mut quiz.questions {
                        q.question = format!("{name} {}", q.question);
                        q.options = (0..options).map(|o| format!("option {o}")).collect();
                        q.answer = answer;
                    }
                    let places = places(&quiz);
                    for place in 0..options {
                        let right = places.iter().filter(|p| **p == place).count();
                        assert!(right <= 2, "{name}, answer {answer}: {places:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_quiz_keeps_its_order_and_another_one_has_its_own() {
        let mut other = quiz();
        other.questions[0].question = "Another question?".into();
        assert_eq!(places(&quiz()), places(&quiz()));
        assert_ne!(places(&quiz()), places(&other));
    }
}
