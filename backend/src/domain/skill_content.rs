//! A step's notes: why it is there, how it builds on what the user knows (with a code
//! comparison), the exercise, curated links and the done hint. Generated once per skill and
//! target level by the AI and cached (`lesson`); this module builds the template it starts from.

use crate::domain::SkillId;
use crate::domain::stack_plan::steps::Step;
use crate::domain::stack_plan::{CodePair, Exercise, StackPlan};

pub mod code;
pub mod lesson;
mod link;
pub mod pick;

pub use code::{CodeSnippets, FrameworkSnippet, LanguageSide, SnippetKind};
pub use lesson::{AiNotes, ExplainAction, ExplainKind, LessonSection, explain_actions, with_ai};
pub use link::Link;
use link::link;
pub use pick::{CodeFacts, step_code};

/// Shown when the AI could not write the notes.
pub const UNAVAILABLE: &str =
    "AI coach unavailable. Showing the template note; the path and exercise are unchanged.";
/// Shown when the user switched AI assistance off.
pub const SWITCHED_OFF: &str =
    "AI assistance is off. Showing the template note; turn it on for the lesson.";
/// The longest one-line hint Path shows.
const HINT_MAX: usize = 160;

/// Who wrote a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentSource {
    /// The AI, validated and cached.
    Ai,
    /// The fixed template.
    Template,
}

/// How a step builds on what the user knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transfer {
    /// "Coming from Django", "New for you" or "Putting it together".
    pub title: String,
    /// Who wrote `text`.
    pub source: ContentSource,
    /// The note.
    pub text: String,
    /// Its first sentence, for Path's overview.
    pub hint: String,
    /// The same small thing in a skill the user knows and the new one.
    pub code: Option<CodePair>,
}

/// A step's notes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepContent {
    /// The step's skill.
    pub skill_id: SkillId,
    /// Why it is on the path.
    pub why: String,
    /// Why the template shows; `None` for the AI's notes.
    pub notice: Option<String>,
    /// How it builds on what the user knows.
    pub transfer: Transfer,
    /// What to build.
    pub exercise: Exercise,
    /// Curated links.
    pub resources: Vec<Link>,
    /// "Finish the exercise, then mark it done to earn +80 XP."
    pub done_hint: String,
    /// The AI's longer lesson; `None` in the template.
    pub lesson: Option<Vec<LessonSection>>,
    /// The "explain more" actions; none in the template.
    pub explain: Vec<ExplainAction>,
}

/// The template notes of `step`; `code` is its comparison with the name of the known
/// framework it starts from, if any; `notice` says why the AI's notes are not shown.
#[must_use]
pub fn template_content(
    plan: &StackPlan,
    step: &Step,
    code: Option<(Option<String>, CodePair)>,
    notice: &str,
) -> StepContent {
    let c = &plan.capstone;
    let (from, code) = code.map_or((None, None), |(from, pair)| (from, Some(pair)));
    let (title, why, text, exercise, resources) = if let Some(s) = &step.skill {
        let title = match (&s.carry, from) {
            (Some(carry), _) => format!("Coming from {}", carry.from),
            (None, Some(from)) => format!("Coming from {from}"),
            (None, None) => "New for you".to_owned(),
        };
        (title, &s.why, &s.template, s.exercise.clone(), &s.resources)
    } else {
        let exercise = Exercise {
            prompt: c.exercise.clone(),
            items: c.items.clone(),
        };
        (
            "Putting it together".to_owned(),
            &c.why,
            &c.why,
            exercise,
            &c.resources,
        )
    };
    let xp = step.xp();
    StepContent {
        skill_id: step.skill_id,
        why: why.clone(),
        notice: Some(notice.to_owned()),
        transfer: Transfer {
            title,
            source: ContentSource::Template,
            hint: hint_of(text),
            text: text.clone(),
            code,
        },
        exercise,
        resources: resources.iter().map(link).collect(),
        done_hint: if xp > 0 {
            format!("Finish the exercise, then mark it done to earn +{xp} XP.")
        } else {
            "Finish the exercise, then mark the capstone done to complete your path.".into()
        },
        lesson: None,
        explain: Vec::new(),
    }
}

/// The first sentence of `text`, cut to [`HINT_MAX`] characters.
#[must_use]
pub fn hint_of(text: &str) -> String {
    let end = (text.char_indices())
        .find(|(i, c)| matches!(c, '.' | '!' | '?') && text[i + 1..].starts_with([' ', '\n']))
        .map_or(text.len(), |(i, _)| i + 1);
    let first = text[..end].trim();
    if first.chars().count() > HINT_MAX {
        let cut: String = first.chars().take(HINT_MAX - 1).collect();
        format!("{cut}…")
    } else {
        first.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::stack_plan::steps::steps_of;
    use crate::domain::stack_plan::tests::{plan, skill};
    use crate::domain::stack_plan::{Carry, CodeSample};

    fn pair() -> CodePair {
        let s = |label: &str| CodeSample {
            label: label.into(),
            code: String::new(),
        };
        CodePair {
            from: s("a"),
            to: s("b"),
        }
    }

    #[test]
    fn the_template_title_says_where_the_step_starts_from() {
        let mut carried = skill("a", &[]);
        carried.carry = Some(Carry {
            from: "Django".into(),
            to: "Ecto".into(),
            text: String::new(),
        });
        carried.template = "Like Django. Then more.".into();
        let p = plan(vec![carried, skill("b", &[])]);
        let steps = steps_of(&p);
        let a = template_content(&p, &steps[0], None, UNAVAILABLE);
        assert_eq!(a.transfer.title, "Coming from Django");
        assert_eq!(a.transfer.hint, "Like Django.");
        assert_eq!(
            (a.transfer.source, a.notice.as_deref()),
            (ContentSource::Template, Some(UNAVAILABLE))
        );
        assert_eq!(
            a.done_hint,
            "Finish the exercise, then mark it done to earn +80 XP."
        );
        let framework = Some((Some("Flask".into()), pair()));
        let b = template_content(&p, &steps[1], framework, SWITCHED_OFF);
        assert_eq!(b.transfer.title, "Coming from Flask");
        assert_eq!(b.transfer.code, Some(pair()));
        let new = template_content(&p, &steps[1], Some((None, pair())), UNAVAILABLE);
        assert_eq!(new.transfer.title, "New for you");
        let cap = template_content(&p, &steps[2], None, UNAVAILABLE);
        assert_eq!(cap.transfer.title, "Putting it together");
        assert_eq!(
            (cap.exercise.prompt.as_str(), cap.why.as_str()),
            ("Ship it", "Together")
        );
        assert!(cap.done_hint.ends_with("complete your path."));
    }

    #[test]
    fn a_hint_is_the_first_sentence_cut_to_fit() {
        assert_eq!(hint_of("One. Two."), "One.");
        assert_eq!(hint_of("Ends with v1.2 inside"), "Ends with v1.2 inside");
        assert_eq!(hint_of("Why? Because"), "Why?");
        let long = "x".repeat(200);
        let hint = hint_of(&long);
        assert_eq!(hint.chars().count(), HINT_MAX);
        assert!(hint.ends_with('…'));
    }
}
