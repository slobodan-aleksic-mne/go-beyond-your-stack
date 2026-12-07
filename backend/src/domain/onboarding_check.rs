//! The onboarding wizard's check (route 10): the draft validated step by step, each step's
//! summary, the progress and whether the gap can be analysed. Nothing is saved; the same
//! draft rules guard `POST /api/v1/users`.

pub mod draft;
pub mod step;

pub use draft::{CheckedDraft, Draft, check_draft};
pub use step::WizardStep;

use crate::domain::{FieldErrors, GoalKind, NewGoal};

/// What the check reads: the draft checked, the name typed and the steps confirmed.
#[derive(Debug, Clone)]
pub struct DraftFacts<'a> {
    /// The name as typed.
    pub name: &'a str,
    /// The steps the user confirmed with Continue or Done.
    pub confirmed: Vec<WizardStep>,
    /// The draft checked.
    pub checked: CheckedDraft,
}

/// One step's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepCheck {
    /// Which step.
    pub step: WizardStep,
    /// Valid and confirmed.
    pub done: bool,
    /// Its one-line summary.
    pub summary: String,
}

/// The whole check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WizardCheck {
    /// Per step, in order.
    pub steps: Vec<StepCheck>,
    /// Steps done.
    pub done_count: usize,
    /// The progress bar, 0–100.
    pub percent: u8,
    /// Every step done: the gap can be analysed.
    pub can_analyze: bool,
    /// "Ready. Ana, Python / Django to Elixir / Phoenix."
    pub ready_text: String,
    /// The goal's kind as picked.
    pub goal_type: Option<GoalKind>,
    /// "3 added".
    pub added_text: String,
    /// Every field error.
    pub errors: FieldErrors,
}

/// The check of the draft `f`: a step is done when it is valid and the user confirmed it.
/// The goal step asks for a goal until one is picked.
#[must_use]
pub fn wizard_check(f: DraftFacts<'_>) -> WizardCheck {
    let CheckedDraft {
        mut errors,
        invalid,
        home,
        skills,
        goal_kind,
        goal,
        ..
    } = f.checked;
    if goal_kind.is_none() {
        errors.add("goal", "Pick a goal.");
    }
    let goal_text = goal.as_ref().map(goal_summary).unwrap_or_default();
    let summary = |step| match step {
        WizardStep::Name => f.name.trim().to_owned(),
        WizardStep::Home => home
            .clone()
            .unwrap_or_else(|| "No home stack yet · starting fresh".into()),
        WizardStep::Skills if skills.is_empty() => {
            "No skills yet · add them later on Profile".into()
        }
        WizardStep::Skills => skills.join(" · "),
        WizardStep::Goal => goal_text.clone(),
    };
    let steps: Vec<StepCheck> = (WizardStep::ALL.into_iter())
        .map(|step| StepCheck {
            step,
            done: !invalid.contains(&step) && f.confirmed.contains(&step),
            summary: summary(step),
        })
        .collect();
    let done_count = steps.iter().filter(|s| s.done).count();
    let can_analyze = done_count == steps.len();
    let ready_text = match goal.as_ref().filter(|_| can_analyze) {
        Some(goal) => {
            let target = if goal.kind == GoalKind::Stack {
                goal.title.clone()
            } else {
                goal_text
            };
            let from = home.as_deref().unwrap_or("starting fresh");
            format!("Ready. {}, {from} to {target}.", f.name.trim())
        }
        None => "Finish all steps to see your gap.".to_owned(),
    };
    WizardCheck {
        percent: u8::try_from(done_count * 100 / steps.len()).unwrap_or(100),
        done_count,
        can_analyze,
        ready_text,
        goal_type: goal_kind,
        added_text: format!("{} added", skills.len()),
        errors,
        steps,
    }
}

/// "New stack · Elixir / Phoenix", "Role · Backend Engineer · Rust", "Project · A chat app".
fn goal_summary(goal: &NewGoal) -> String {
    match goal.kind {
        GoalKind::Stack => format!("New stack · {}", goal.title),
        GoalKind::Role => format!("Role · {}", goal.title),
        GoalKind::Project => {
            let text = goal.description.as_deref().unwrap_or(&goal.title);
            format!("Project · {text}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn goal(kind: GoalKind, title: &str, description: Option<&str>) -> NewGoal {
        NewGoal {
            kind,
            title: title.into(),
            stack: "elixir".into(),
            role: None,
            description: description.map(Into::into),
        }
    }

    fn facts(invalid: &[WizardStep], goal: Option<NewGoal>) -> DraftFacts<'static> {
        DraftFacts {
            name: " Ana ",
            confirmed: WizardStep::ALL.to_vec(),
            checked: CheckedDraft {
                errors: FieldErrors::default(),
                invalid: invalid.iter().copied().collect(),
                home: Some("Python / Django".into()),
                chain: Some("Python / Django".into()),
                skills: vec!["Python 4 (6 y)".into(), "Django 4 (5 y)".into()],
                goal_kind: goal.as_ref().map(|g| g.kind),
                goal,
                goal_stacks: Vec::new(),
            },
        }
    }

    #[test]
    fn a_valid_confirmed_draft_is_ready() {
        let elixir = goal(GoalKind::Stack, "Elixir / Phoenix", None);
        let c = wizard_check(facts(&[], Some(elixir)));
        assert!(c.can_analyze && c.errors.is_empty());
        assert_eq!((c.done_count, c.percent), (4, 100));
        assert_eq!(
            c.ready_text,
            "Ready. Ana, Python / Django to Elixir / Phoenix."
        );
        assert_eq!(c.steps[0].summary, "Ana");
        assert_eq!(c.steps[2].summary, "Python 4 (6 y) · Django 4 (5 y)");
        assert_eq!(c.steps[3].summary, "New stack · Elixir / Phoenix");
        assert_eq!(
            (c.added_text.as_str(), c.goal_type),
            ("2 added", Some(GoalKind::Stack))
        );
    }

    #[test]
    fn invalid_and_unconfirmed_steps_are_not_done() {
        let role = goal(GoalKind::Role, "Backend Engineer · Rust", None);
        let mut f = facts(&[WizardStep::Home, WizardStep::Skills], Some(role));
        f.confirmed = vec![WizardStep::Name, WizardStep::Home, WizardStep::Skills];
        let c = wizard_check(f);
        let done: Vec<_> = c.steps.iter().map(|s| s.done).collect();
        assert_eq!(done, [true, false, false, false]);
        assert_eq!((c.done_count, c.percent, c.can_analyze), (1, 25, false));
        assert_eq!(c.ready_text, "Finish all steps to see your gap.");
        assert_eq!(c.steps[3].summary, "Role · Backend Engineer · Rust");
    }

    #[test]
    fn a_newcomer_with_a_project_reads_plainly() {
        let chat = goal(GoalKind::Project, "A chat", Some("A chat app"));
        let mut f = facts(&[], Some(chat));
        (f.checked.home, f.checked.skills) = (None, Vec::new());
        let c = wizard_check(f);
        assert_eq!(c.steps[1].summary, "No home stack yet · starting fresh");
        assert_eq!(
            c.steps[2].summary,
            "No skills yet · add them later on Profile"
        );
        assert_eq!(
            c.ready_text,
            "Ready. Ana, starting fresh to Project · A chat app."
        );
        let untitled = goal(GoalKind::Project, "T", None);
        assert_eq!(goal_summary(&untitled), "Project · T");
    }

    #[test]
    fn the_goal_step_asks_for_a_goal() {
        let c = wizard_check(facts(&[WizardStep::Goal], None));
        let last = &c.steps[3];
        assert_eq!((last.done, last.summary.as_str()), (false, ""));
        assert_eq!(c.errors.get("goal"), Some("Pick a goal."));
        assert_eq!((c.goal_type, c.percent), (None, 75));
    }
}
