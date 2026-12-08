//! The level check that follows a skill step: completion is not mastery, so the user sets
//! the level, through the AI quiz when AI assistance is on or by picking it.

use crate::domain::SkillId;
use crate::domain::skill_quiz;
use crate::domain::stack_plan::states::{StepState, last_done};

/// The level dialog after a skill step is done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelCheck {
    /// The skill.
    pub skill_id: SkillId,
    /// Its short name.
    pub name: String,
    /// The user's level now.
    pub current: u8,
    /// The step's target.
    pub target: u8,
    /// Whether the AI level quiz is offered.
    pub quiz: bool,
    /// The quiz's offer, or why the user picks the level instead.
    pub quiz_text: String,
}

impl LevelCheck {
    /// "Was 1 · step target 3".
    #[must_use]
    pub fn note(&self) -> String {
        format!("Was {} · step target {}", self.current, self.target)
    }

    /// Levels 1–5 with their buttons: up to the current one keeps it.
    #[must_use]
    pub fn options(&self) -> Vec<(u8, String)> {
        (1..=5)
            .map(|l| {
                let action = if l <= self.current {
                    format!("Keep level {}", self.current)
                } else {
                    format!("Set {} to level {l}", self.name)
                };
                (l, action)
            })
            .collect()
    }
}

/// Whether the level dialog can offer the AI quiz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuizOffer {
    /// A model is configured and AI assistance is on.
    Ai,
    /// The user switched AI assistance off.
    SwitchedOff,
    /// No model is configured (`LLM_PROVIDER=failing`).
    Unavailable,
}

/// The level check for the skill step just done; `None` after the capstone. The AI quiz
/// is offered when `offer` allows it; otherwise the user picks the level, told why.
#[must_use]
pub fn level_check(
    states: &[StepState],
    level: Option<u8>,
    offer: QuizOffer,
) -> Option<LevelCheck> {
    let last = &last_done(states)?.step;
    let s = last.skill.as_ref()?;
    Some(LevelCheck {
        skill_id: last.skill_id,
        name: last.short.clone(),
        current: level.unwrap_or(s.base),
        target: s.target,
        quiz: offer == QuizOffer::Ai,
        quiz_text: match offer {
            QuizOffer::Ai => skill_quiz::OFFER,
            QuizOffer::SwitchedOff => skill_quiz::OFF,
            QuizOffer::Unavailable => skill_quiz::UNAVAILABLE,
        }
        .into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::Trail;
    use crate::domain::stack_plan::states::states_of;
    use crate::domain::stack_plan::steps::tests::sample;

    #[test]
    fn only_a_skill_step_asks_for_the_level() {
        let at = |done| states_of(&Trail::new(sample(), done), false);
        assert_eq!(level_check(&at(0), None, QuizOffer::Ai), None);
        assert_eq!(
            level_check(&at(5), None, QuizOffer::Ai),
            None,
            "the capstone has no level"
        );
        let off = level_check(&at(1), None, QuizOffer::SwitchedOff).unwrap();
        assert_eq!((off.quiz, off.quiz_text.as_str()), (false, skill_quiz::OFF));
        let check = level_check(&at(1), Some(2), QuizOffer::Unavailable).unwrap();
        assert_eq!((check.current, check.target, check.quiz), (2, 3, false));
        assert_eq!(check.quiz_text, skill_quiz::UNAVAILABLE);
        assert_eq!(check.note(), "Was 2 · step target 3");
        let options = check.options();
        assert_eq!(options[1], (2, "Keep level 2".into()));
        assert_eq!(options[2], (3, "Set a to level 3".into()));
        let on = level_check(&at(1), None, QuizOffer::Ai).unwrap();
        assert_eq!(
            (on.current, on.quiz, on.quiz_text.as_str()),
            (0, true, skill_quiz::OFFER)
        );
    }
}
