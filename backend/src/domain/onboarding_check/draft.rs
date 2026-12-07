//! The onboarding draft's rules, shared by the wizard's check (route 10) and by
//! `POST /api/v1/users`: the name, the home stack with years and a level for each of its
//! skills, skills from the graph, and one goal from the goal lists.

use std::collections::BTreeSet;

use super::WizardStep;
use crate::domain::graph::SkillGraph;
use crate::domain::stack_catalog::{StackCatalog, StackChoice};
use crate::domain::user_goal::GoalChoice;
use crate::domain::user_skill::check_inputs;
use crate::domain::validation::{FieldErrors, NAME_MAX};
use crate::domain::{GoalKind, NewGoal, UserSkillInput};

mod home;

/// What the wizard collected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    /// The name as typed.
    pub name: String,
    /// The home stack; blank for a newcomer.
    pub home_stack: String,
    /// The skills the user has.
    pub skills: Vec<UserSkillInput>,
    /// The goal picked; `None` leaves the goal step open.
    pub goal: Option<GoalChoice>,
}

/// The draft checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedDraft {
    /// Every field error; empty when the draft can be saved.
    pub errors: FieldErrors,
    /// The steps with an error, or the goal step while no goal is picked.
    pub invalid: BTreeSet<WizardStep>,
    /// The home stack as shown: its chain label, else the trimmed text; `None` for a newcomer.
    pub home: Option<String>,
    /// The home stack's chain label when it is in the list.
    pub chain: Option<String>,
    /// Each skill the graph knows as "Python 4 (6 y)".
    pub skills: Vec<String>,
    /// The kind of goal picked, even one that does not resolve.
    pub goal_kind: Option<GoalKind>,
    /// The goal, when it resolved.
    pub goal: Option<NewGoal>,
    /// The goal stacks for the home stack, nearest first.
    pub goal_stacks: Vec<StackChoice>,
}

/// Checks `draft` against the stack catalog, the general role titles `roles` and the skill
/// graph. Each step's errors are kept apart, so a step's validity never depends on key names.
#[must_use]
pub fn check_draft(
    catalog: &StackCatalog,
    roles: &[String],
    graph: &SkillGraph,
    draft: &Draft,
) -> CheckedDraft {
    let mut name = FieldErrors::default();
    name.text("name", &draft.name, NAME_MAX);
    let mut skill_errors = FieldErrors::default();
    check_inputs(&draft.skills, &mut skill_errors);
    let mut skills = Vec::new();
    for s in &draft.skills {
        match graph.get(s.skill_id) {
            Some(node) => skills.push(format!("{} {} ({} y)", node.name, s.level, s.years)),
            None => skill_errors.add("skills", "Pick skills from the list."),
        }
    }
    let raw = draft.home_stack.trim();
    let mut home_errors = FieldErrors::default();
    let chain = home::check(catalog, raw, &draft.skills, &skill_errors, &mut home_errors);
    let goal_stacks = catalog.goal_choices(chain.as_deref().unwrap_or_default());
    let mut goal_errors = FieldErrors::default();
    let goal = (draft.goal.as_ref()).and_then(|choice| {
        match choice.resolve(catalog, roles) {
            // The wizard shows one message for the goal step, whichever field it is about.
            Err(errors) => errors
                .into_map()
                .into_values()
                .for_each(|m| goal_errors.add("goal", m)),
            // A stack goal comes from the list for this home stack, which leaves out the
            // user's own language.
            Ok(goal)
                if goal.kind == GoalKind::Stack
                    && !goal_stacks.iter().any(|c| c.value == goal.stack) =>
            {
                goal_errors.add("goal", "Pick a stack from the list for your home stack.");
            }
            Ok(goal) => return Some(goal),
        }
        None
    });
    let mut errors = FieldErrors::default();
    let mut invalid = BTreeSet::new();
    let parts = [
        (WizardStep::Name, name),
        (WizardStep::Home, home_errors),
        (WizardStep::Skills, skill_errors),
        (WizardStep::Goal, goal_errors),
    ];
    for (step, step_errors) in parts {
        if !step_errors.is_empty() || (step == WizardStep::Goal && goal.is_none()) {
            invalid.insert(step);
        }
        errors.merge(step_errors);
    }
    CheckedDraft {
        errors,
        invalid,
        home: chain
            .clone()
            .or_else(|| (!raw.is_empty()).then(|| raw.to_owned())),
        chain,
        skills,
        goal_kind: draft.goal.as_ref().map(GoalChoice::kind),
        goal,
        goal_stacks,
    }
}
