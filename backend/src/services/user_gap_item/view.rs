//! The gap view of a journey: the domain's cards and tree, fed with the user's levels, home
//! stack and the catalog's languages.

use std::collections::{HashMap, HashSet};

use crate::domain::stack_catalog::{StackCatalog, goal_label};
use crate::domain::user_gap_item::{Origins, addable};
use crate::domain::{GoalKind, SkillId};
use crate::services::journey::Journey;
use crate::views::skill_tree::{Lineage, TreeInput, stack_tree};
use crate::views::user_gap_item::{GapFacts, GapView, gap_review, gap_view};

/// The longest project title the quest shows.
const TITLE_MAX: usize = 70;

/// "Python / Django → Elixir / Phoenix", or "Project: …" for a project goal.
fn title(journey: &Journey) -> String {
    let goal = &journey.goal.goal;
    let home = journey.user.home_stack.as_deref().unwrap_or("Your stack");
    match goal.kind {
        GoalKind::Project if goal.title.chars().count() > TITLE_MAX => {
            let cut: String = goal.title.chars().take(TITLE_MAX - 1).collect();
            format!("Project: {cut}…")
        }
        GoalKind::Project => format!("Project: {}", goal.title),
        GoalKind::Role => format!("{home} → {}", goal.title),
        GoalKind::Stack => format!("{home} → {}", journey.plan.title),
    }
}

/// The gap of `journey`.
#[must_use]
pub fn gap_of(journey: &Journey, catalog: &StackCatalog) -> GapView {
    let states = journey.states();
    let graph = &journey.graph;
    let levels: HashMap<SkillId, u8> = journey
        .profile
        .iter()
        .map(|s| (s.skill_id, s.level))
        .collect();
    let home: Vec<SkillId> = journey
        .user
        .home_stack
        .as_deref()
        .and_then(|h| catalog.home_chain(h))
        .map_or_else(Vec::new, |c| c.ids.clone());
    let languages: HashSet<SkillId> = catalog.rows.iter().map(|r| r.language).collect();
    let language = journey
        .base
        .skills
        .first()
        .map(|s| s.skill_id)
        .filter(|id| languages.contains(id));
    let lineage = Lineage { graph, language };
    let built = journey.is_built();
    let tree = stack_tree(&TreeInput {
        plan: &journey.plan,
        states: &states,
        built,
        levels: &levels,
        home: &home,
        lineage,
        languages: &languages,
    });
    let mut homes: Vec<String> = Vec::new();
    for name in journey
        .plan
        .skills
        .iter()
        .filter_map(|s| s.home_id)
        .filter_map(|h| graph.get(h))
    {
        if !homes.contains(&name.name) {
            homes.push(name.name.clone());
        }
    }
    let goal = &journey.goal.goal;
    let badge = match goal.kind {
        GoalKind::Stack => None,
        GoalKind::Role => Some(format!("Role · {}", goal.title)),
        GoalKind::Project => Some(format!("Project · {}", goal.title)),
    };
    let title = title(journey);
    let stack = goal_label(&catalog.plans, &goal.stack);
    let in_stack: HashSet<SkillId> = (catalog.plans.get(&goal.stack).into_iter())
        .flat_map(|p| p.skills.iter().map(|s| s.skill_id))
        .collect();
    let facts = GapFacts {
        plan: &journey.plan,
        states: &states,
        built,
        version: journey.version(),
        per_week: journey.per_week,
        title: &title,
        goal_label: badge.as_deref(),
        homes: &homes,
        goal: if goal.kind == GoalKind::Project {
            "your project"
        } else {
            &goal.title
        },
        origins: Origins {
            stack: &stack,
            in_stack: &in_stack,
            role: goal.role.as_deref(),
            reached: &journey.reached,
            suggestions: &journey.suggestions,
        },
    };
    gap_view(
        &facts,
        tree,
        (goal.kind == GoalKind::Project).then(|| gap_review(&journey.suggestions, &journey.have)),
        addable(&journey.base, &journey.edits, &journey.have),
    )
}
