//! Cross-entity business rules on the real seed data: the onboarding draft's rules, which
//! read the stack catalog, the skill graph and the role titles together.

#[allow(dead_code, unused_imports)]
mod support;

use backend::domain::graph::SkillGraph;
use backend::domain::onboarding_check::{CheckedDraft, Draft, WizardStep, check_draft};
use backend::domain::user_goal::GoalChoice;
use backend::domain::{GoalKind, SkillId, UserSkillInput};

use support::catalog;
use support::in_memory::Store;

/// Ana's draft: Python / Django with both skills, aiming for Elixir.
fn ana(store: &Store) -> Draft {
    let tables = store.lock();
    let skill = |name, level, years| UserSkillInput {
        skill_id: tables.skill_named(name),
        level,
        years,
    };
    Draft {
        name: " Ana ".into(),
        home_stack: " Python / Django ".into(),
        skills: vec![skill("Python", 4, 6), skill("Django", 4, 5)],
        goal: Some(GoalChoice::Stack {
            stack: "elixir".into(),
        }),
    }
}

/// `draft` checked against the seed.
fn check(store: &Store, draft: &Draft) -> CheckedDraft {
    let tables = store.lock();
    let graph = SkillGraph::new(tables.skills.clone());
    check_draft(&catalog(), &tables.job_titles, &graph, draft)
}

fn invalid(c: &CheckedDraft) -> Vec<WizardStep> {
    c.invalid.iter().copied().collect()
}

#[test]
fn anas_draft_is_valid_and_reads_as_her_chain() {
    let store = Store::seeded();
    let c = check(&store, &ana(&store));
    assert!(c.errors.is_empty(), "{:?}", c.errors);
    assert_eq!(invalid(&c), []);
    assert_eq!(c.home.as_deref(), Some("Python / Django"));
    assert_eq!(c.skills, ["Python 4 (6 y)", "Django 4 (5 y)"]);
    assert_eq!(c.goal_kind, Some(GoalKind::Stack));
    assert!(c.goal_stacks.iter().any(|s| s.value == "elixir"));
}

#[test]
fn a_blank_home_stack_is_a_newcomer() {
    let store = Store::seeded();
    let mut draft = ana(&store);
    (draft.home_stack, draft.skills) = ("   ".into(), Vec::new());
    let c = check(&store, &draft);
    assert_eq!(invalid(&c), []);
    assert_eq!((c.home, c.chain), (None, None));
}

#[test]
fn the_home_stack_must_be_listed_and_have_its_skills() {
    let store = Store::seeded();
    let mut draft = ana(&store);
    draft.home_stack = "Cobol".into();
    let c = check(&store, &draft);
    assert_eq!(
        c.errors.get("homeStack"),
        Some("Pick your home stack from the list.")
    );
    assert_eq!((c.home.as_deref(), c.chain), (Some("Cobol"), None));
    let mut draft = ana(&store);
    draft.skills[1].years = 61;
    draft.skills[0].level = 0;
    let c = check(&store, &draft);
    let both = "Enter your years and level for Python and Django.";
    assert_eq!(c.errors.get("homeStack"), Some(both));
    assert_eq!(invalid(&c), [WizardStep::Home, WizardStep::Skills]);
}

#[test]
fn skills_are_from_the_graph_and_added_once() {
    let store = Store::seeded();
    let mut draft = ana(&store);
    let python = draft.skills[0];
    let unknown = UserSkillInput {
        skill_id: SkillId::new_custom(),
        ..python
    };
    draft.skills.extend([python, unknown]);
    let c = check(&store, &draft);
    assert_eq!(
        c.errors.get("skills"),
        Some("Each skill can be added once.")
    );
    assert_eq!(c.skills.len(), 3, "the unknown one has no summary");
    assert_eq!(invalid(&c), [WizardStep::Skills]);
}

#[test]
fn the_goal_resolves_from_the_lists() {
    let store = Store::seeded();
    let mut draft = ana(&store);
    draft.goal = None;
    let c = check(&store, &draft);
    assert_eq!(
        (invalid(&c), c.errors.get("goal")),
        (vec![WizardStep::Goal], None)
    );
    draft.goal = Some(GoalChoice::Project {
        description: " ".into(),
        stack: None,
    });
    let c = check(&store, &draft);
    assert!(
        c.errors.get("goal").is_some(),
        "a blank description shows on the goal step"
    );
    assert_eq!(c.goal_kind, Some(GoalKind::Project));
    draft.goal = Some(GoalChoice::Role {
        role: "Backend Engineer".into(),
        stack: None,
    });
    let c = check(&store, &draft);
    assert_eq!(c.errors.get("goal"), Some("Pick a stack from the list."));
    let python = (c.goal_stacks.iter()).find(|s| s.label == "Python");
    assert!(python.is_none(), "her own language is left out");
}
