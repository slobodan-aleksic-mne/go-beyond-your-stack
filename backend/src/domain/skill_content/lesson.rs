//! What the AI adds to a step's notes: a transfer note in its own words and a longer lesson,
//! checked before use, plus the fixed "explain more" actions it can answer.

use serde::{Deserialize, Serialize};

use super::{ContentSource, StepContent, hint_of};

/// Sections a lesson must have.
const SECTIONS: std::ops::RangeInclusive<usize> = 2..=6;
/// The longest section title.
const TITLE_MAX: usize = 80;
/// The longest transfer note or section text.
const TEXT_MAX: usize = 1_500;

/// One section of the AI's lesson.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LessonSection {
    /// "From what you know".
    pub title: String,
    /// The section.
    pub text: String,
}

/// The AI's part of a step's notes, as the model returns it and the cache keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiNotes {
    /// How the step builds on what the user knows.
    pub transfer: String,
    /// The longer lesson.
    pub lesson: Vec<LessonSection>,
}

impl AiNotes {
    /// The notes with text trimmed, or `None` when they break a rule: 2–6 sections, no empty
    /// or overlong text.
    #[must_use]
    pub fn checked(self) -> Option<Self> {
        let fits = |text: &str, max: usize| !text.is_empty() && text.chars().count() <= max;
        let transfer = self.transfer.trim().to_owned();
        let lesson: Vec<LessonSection> = (self.lesson.into_iter())
            .map(|s| LessonSection {
                title: s.title.trim().to_owned(),
                text: s.text.trim().to_owned(),
            })
            .collect();
        let sections_fit =
            (lesson.iter()).all(|s| fits(&s.title, TITLE_MAX) && fits(&s.text, TEXT_MAX));
        (fits(&transfer, TEXT_MAX) && SECTIONS.contains(&lesson.len()) && sections_fit)
            .then_some(Self { transfer, lesson })
    }
}

/// An "explain more" action; the AI answers each once per step and caches it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExplainKind {
    /// Through the user's home language.
    Home,
    /// Another example.
    Example,
    /// Common mistakes.
    Mistakes,
}

impl ExplainKind {
    /// Its name in the API and the cache: "home", "example" or "mistakes".
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Example => "example",
            Self::Mistakes => "mistakes",
        }
    }

    /// The kind named `name`, if any.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        [Self::Home, Self::Example, Self::Mistakes]
            .into_iter()
            .find(|k| k.as_str() == name)
    }
}

/// An action with its button label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplainAction {
    /// Which one.
    pub kind: ExplainKind,
    /// "Explain it through Python".
    pub label: String,
}

/// The actions a step offers: through `home` (only when the user has a home language), another
/// example, common mistakes.
#[must_use]
pub fn explain_actions(home: Option<&str>) -> Vec<ExplainAction> {
    let action = |kind, label: &str| ExplainAction {
        kind,
        label: label.to_owned(),
    };
    let through = home.map(|h| action(ExplainKind::Home, &format!("Explain it through {h}")));
    (through.into_iter())
        .chain([
            action(ExplainKind::Example, "Show another example"),
            action(ExplainKind::Mistakes, "Common mistakes"),
        ])
        .collect()
}

/// `template` with the AI's transfer note, lesson and actions, labelled as the AI's.
#[must_use]
pub fn with_ai(template: StepContent, notes: AiNotes, home: Option<&str>) -> StepContent {
    let mut c = template;
    c.notice = None;
    c.transfer.source = ContentSource::Ai;
    c.transfer.hint = hint_of(&notes.transfer);
    c.transfer.text = notes.transfer;
    c.lesson = Some(notes.lesson);
    c.explain = explain_actions(home);
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::skill_content::{UNAVAILABLE, template_content};
    use crate::domain::stack_plan::steps::steps_of;
    use crate::domain::stack_plan::tests::{plan, skill};

    fn section(title: &str, text: &str) -> LessonSection {
        LessonSection {
            title: title.into(),
            text: text.into(),
        }
    }

    fn notes(transfer: &str, lesson: Vec<LessonSection>) -> AiNotes {
        AiNotes {
            transfer: transfer.into(),
            lesson,
        }
    }

    #[test]
    fn notes_are_trimmed_and_must_fit() {
        let two = vec![section(" A ", " a "), section("B", "b")];
        let ok = notes(" Like Django. ", two.clone()).checked().unwrap();
        assert_eq!(ok.transfer, "Like Django.");
        assert_eq!(ok.lesson[0], section("A", "a"));
        assert_eq!(notes("  ", two.clone()).checked(), None, "no transfer");
        assert_eq!(
            notes("x", vec![section("A", "a")]).checked(),
            None,
            "one section"
        );
        assert_eq!(
            notes("x", vec![section("A", ""); 2]).checked(),
            None,
            "empty text"
        );
        let long_title = vec![section(&"t".repeat(81), "a"), section("B", "b")];
        assert_eq!(notes("x", long_title).checked(), None);
        assert_eq!(notes(&"x".repeat(1_501), two).checked(), None);
        assert_eq!(
            notes("x", vec![section("A", "a"); 7]).checked(),
            None,
            "seven"
        );
    }

    #[test]
    fn the_actions_explain_through_the_home_language_only_when_there_is_one() {
        let labels = |home| {
            explain_actions(home)
                .into_iter()
                .map(|a| a.label)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            labels(Some("Python")),
            [
                "Explain it through Python",
                "Show another example",
                "Common mistakes"
            ]
        );
        assert_eq!(labels(None).len(), 2);
        for kind in [
            ExplainKind::Home,
            ExplainKind::Example,
            ExplainKind::Mistakes,
        ] {
            assert_eq!(ExplainKind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(ExplainKind::parse("free text"), None);
    }

    #[test]
    fn ai_notes_replace_the_template_text_and_drop_the_notice() {
        let p = plan(vec![skill("a", &[])]);
        let template = template_content(&p, &steps_of(&p)[0], None, UNAVAILABLE);
        let lesson = vec![section("A", "a"), section("B", "b")];
        let c = with_ai(
            template,
            notes("Maps over. More.", lesson.clone()),
            Some("Python"),
        );
        assert_eq!((c.notice, c.transfer.source), (None, ContentSource::Ai));
        assert_eq!(
            (c.transfer.text.as_str(), c.transfer.hint.as_str()),
            ("Maps over. More.", "Maps over.")
        );
        assert_eq!((c.lesson, c.explain.len()), (Some(lesson), 3));
    }
}
