//! The Profile goal card: what the goal is, how far the path got, what comes next and what
//! carries over; and, once the last step is done, where the finished goal was saved.

use super::carry::{CarryOver, carry_over};
use super::facts::CardFacts;
use super::finished::{GoalFinished, finished_goal};
use crate::domain::stack_plan::steps::Step;
use crate::domain::user_path::weeks_text;
use crate::domain::{GoalKind, StackDistance, StudyTime, percent};

/// The card's one button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardAction {
    /// "Continue my path".
    pub label: String,
    /// The client route it opens.
    pub to: String,
}

/// The goal card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoalCard {
    /// "Your goal · New stack", "Finished goal · Role".
    pub type_label: String,
    /// The goal's title.
    pub title: String,
    /// From the home stack; `None` without one.
    pub distance: Option<StackDistance>,
    /// "Path version 2", or "No learning path yet".
    pub progress_label: String,
    /// "3 of 7 steps"; `None` before the path is built.
    pub progress_count: Option<String>,
    /// Done steps in percent.
    pub progress_percent: u8,
    /// "Next: Ecto · about 3 weeks left".
    pub next_text: String,
    /// `None` once finished: choosing the next goal is the one action.
    pub primary: Option<CardAction>,
    /// "Change goal", or "Choose your next goal" once finished.
    pub change_label: String,
    /// What carries over.
    pub carry_over: CarryOver,
    /// Set once every step is done.
    pub finished: Option<GoalFinished>,
}

/// The card for `facts`.
#[must_use]
pub fn goal_card(facts: &CardFacts<'_>) -> GoalCard {
    let CardFacts {
        goal,
        plan,
        trail,
        version,
        ..
    } = *facts;
    let (done, steps) = (trail.done(), trail.all());
    let finished = (version > 0 && trail.is_complete()).then(|| finished_goal(goal, steps));
    let kind = match goal.kind {
        GoalKind::Stack => "New stack".to_owned(),
        GoalKind::Role => "Role".to_owned(),
        GoalKind::Project => format!("Project · built with {}", plan.title),
    };
    let state = if finished.is_some() {
        "Finished goal"
    } else {
        "Your goal"
    };
    let (progress_label, progress_count, next_text, primary) = if version == 0 {
        let primary = action("Open the gap analysis", "/gap");
        (
            "No learning path yet".to_owned(),
            None,
            "Review your gap, then generate the path.".to_owned(),
            Some(primary),
        )
    } else {
        let left: StudyTime = trail.ahead().iter().map(Step::time).sum();
        let next = trail.current().map(|next| match left {
            StudyTime::ZERO => format!("Next: {}", next.name),
            _ => format!(
                "Next: {} · {} left",
                next.name,
                weeks_text(left, facts.per_week)
            ),
        });
        let primary = next.is_some().then(|| action("Continue my path", "/path"));
        let next = next.unwrap_or_else(|| "Every step is done. It's saved under Experience; Gap, Path and Progress wait for your next goal.".to_owned());
        (
            format!("Path version {version}"),
            Some(format!("{done} of {} steps", steps.len())),
            next,
            primary,
        )
    };
    GoalCard {
        type_label: format!("{state} · {kind}"),
        title: goal.title.clone(),
        distance: facts.distance,
        progress_label,
        progress_count,
        progress_percent: if version == 0 {
            0
        } else {
            percent(done, steps.len())
        },
        next_text,
        change_label: if finished.is_some() {
            "Choose your next goal"
        } else {
            "Change goal"
        }
        .to_owned(),
        primary,
        carry_over: carry_over(plan),
        finished,
    }
}

/// A button.
fn action(label: &str, to: &str) -> CardAction {
    CardAction {
        label: label.to_owned(),
        to: to.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::NewGoal;
    use crate::domain::stack_plan::Trail;
    use crate::domain::stack_plan::steps::steps_of;
    use crate::domain::stack_plan::tests::{plan, skill};

    /// A goal of `kind` titled "Rust".
    fn goal(kind: GoalKind) -> NewGoal {
        NewGoal {
            kind,
            title: "Rust".into(),
            stack: "rust-lang".into(),
            role: None,
            description: None,
        }
    }

    /// The card for `goal` on a two-skill plan after `done` steps of `version`.
    fn card(goal: &NewGoal, done: usize, version: u32) -> GoalCard {
        let plan = plan(vec![skill("a", &[]), skill("b", &[])]);
        goal_card(&CardFacts {
            goal,
            plan: &plan,
            trail: &Trail::new(steps_of(&plan), done),
            version,
            per_week: StudyTime::from_hours(5),
            distance: Some(StackDistance::Far),
        })
    }

    #[test]
    fn weeks_round_up_to_at_least_one() {
        let at_five = |h| weeks_text(StudyTime::from_hours(h), StudyTime::from_hours(5));
        assert_eq!(at_five(0), "about 1 week");
        assert_eq!(at_five(11), "about 3 weeks");
    }

    #[test]
    fn before_the_path_the_card_opens_the_gap() {
        let card = card(&goal(GoalKind::Stack), 0, 0);
        assert_eq!(card.type_label, "Your goal · New stack");
        assert_eq!(
            (
                card.progress_label.as_str(),
                card.progress_count,
                card.progress_percent
            ),
            ("No learning path yet", None, 0)
        );
        assert_eq!(card.primary.unwrap().to, "/gap");
        assert_eq!(
            (card.change_label.as_str(), card.distance),
            ("Change goal", Some(StackDistance::Far))
        );
        assert_eq!(card.carry_over.head_start, None);
        assert!(
            card.carry_over
                .text
                .unwrap()
                .starts_with("Nothing carries over")
        );
    }

    #[test]
    fn a_built_path_shows_what_comes_next() {
        let card = card(&goal(GoalKind::Role), 1, 2);
        assert_eq!(card.type_label, "Your goal · Role");
        assert_eq!(card.progress_label, "Path version 2");
        assert_eq!(
            (card.progress_count.as_deref(), card.progress_percent),
            (Some("1 of 3 steps"), 33)
        );
        assert_eq!(card.next_text, "Next: b · about 2 weeks left");
        assert_eq!(card.primary.unwrap().label, "Continue my path");
        let capstone = self::card(&goal(GoalKind::Role), 2, 2);
        assert_eq!(
            capstone.next_text, "Next: Build it",
            "no hours left: no weeks"
        );
    }

    #[test]
    fn a_finished_goal_says_where_it_was_saved() {
        let stack = card(&goal(GoalKind::Stack), 3, 1);
        assert_eq!(stack.type_label, "Finished goal · New stack");
        assert_eq!(
            (stack.primary, stack.change_label.as_str()),
            (None, "Choose your next goal")
        );
        let finished = stack.finished.unwrap();
        assert_eq!(finished.title, "Rust is complete");
        assert_eq!(
            finished.text,
            "3 steps · 16 h · 160 XP. Your levels are on Profile → Skills."
        );
        assert!(finished.saved_in.ends_with("Stacks learned."));
        let project = card(&goal(GoalKind::Project), 3, 1);
        assert_eq!(
            project.type_label,
            "Finished goal · Project · built with Test / Stack"
        );
        assert!(project.finished.unwrap().saved_in.ends_with("Projects."));
    }
}
