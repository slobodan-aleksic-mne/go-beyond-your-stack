//! Building the gap view from the plan's step states, and the skills the gap offers.

use super::card::card;
use super::review::GapReview;
use super::view::{GapGroup, GapView, Quest};
use crate::domain::stack_plan::StackPlan;
use crate::domain::stack_plan::states::{StepState, StepStatus};
use crate::domain::user_gap_item::{Origins, missing};
use crate::domain::user_path::weeks_text;
use crate::domain::{SkillId, StackDistance, StudyTime};
use crate::views::skill_tree::SkillTree;

/// What the view is built from.
#[derive(Debug, Clone, Copy)]
pub struct GapFacts<'a> {
    /// The plan as the user sees it.
    pub plan: &'a StackPlan,
    /// Its steps with their states.
    pub states: &'a [StepState],
    /// The path is built.
    pub built: bool,
    /// The latest version.
    pub version: u32,
    /// Study time a week.
    pub per_week: StudyTime,
    /// The quest title.
    pub title: &'a str,
    /// The role or project the goal is.
    pub goal_label: Option<&'a str>,
    /// Home skill names that carry over (for the order note).
    pub homes: &'a [String],
    /// The goal as the list of missing skills names it.
    pub goal: &'a str,
    /// Where the goal's skills come from.
    pub origins: Origins<'a>,
}

/// The view; `tree`, `review` and `addable` are built by the caller from the same states.
#[must_use]
pub fn gap_view(
    facts: &GapFacts<'_>,
    tree: SkillTree,
    review: Option<GapReview>,
    addable: Vec<(SkillId, String)>,
) -> GapView {
    let GapFacts {
        plan,
        states,
        built,
        version,
        per_week,
        ..
    } = *facts;
    let skills: Vec<&StepState> = states.iter().filter(|x| x.step.skill.is_some()).collect();
    let open: Vec<&StepState> = skills
        .iter()
        .copied()
        .filter(|x| x.status != StepStatus::Done)
        .collect();
    let hours = |xs: &[&StepState]| xs.iter().map(|x| u32::from(x.step.hours)).sum::<u32>();
    let xp = |xs: &[&StepState]| xs.iter().map(|x| x.step.xp()).sum::<u32>();
    let (total, left) = (hours(&skills), hours(&open));
    let complete = built && states.iter().all(|x| x.status == StepStatus::Done);
    let rank = |x: &StepState| {
        open.iter()
            .position(|y| y.step.id == x.step.id)
            .map(|i| i + 1)
    };
    let group = |tier: u8, title: &str| {
        let cards: Vec<&StepState> = skills
            .iter()
            .copied()
            .filter(|x| x.step.tier == tier)
            .collect();
        GapGroup {
            id: format!("tier{tier}"),
            title: title.to_owned(),
            meta: format!("{} skills · {} XP", cards.len(), xp(&cards)),
            cards: cards
                .iter()
                .filter_map(|x| card(x, states, built, rank(x)))
                .collect(),
        }
    };
    let about = |h: u32| {
        let text = weeks_text(StudyTime::from_hours(h), per_week);
        format!("A{}", &text[1..])
    };
    let note = if facts.homes.is_empty() {
        "Ordered by the skill graph: prerequisites first.".to_owned()
    } else {
        format!(
            "Ordered by the skill graph: prerequisites first, then what your {} make easier.",
            facts.homes.join(", ")
        )
    };
    let lock_note = match (complete, built) {
        (true, _) => Some("Your path is complete, so this gap no longer changes.".to_owned()),
        (false, true) => Some(format!(
            "Your path (version {version}) is built from this gap. Adding or removing a skill saves a new path version; finished steps stay done and can't be removed."
        )),
        _ => None,
    };
    GapView {
        editable: !complete,
        quest: Quest {
            title: facts.title.to_owned(),
            goal_label: facts.goal_label.map(str::to_owned),
            tier: plan.tier.parse().unwrap_or(StackDistance::Far),
            hours: total,
            xp_total: xp(&skills),
            xp_earned: xp(&skills) - xp(&open),
            head_start: plan.head_start,
            estimate: if built || left < total {
                format!("{} · {left} of {total} h left", about(left))
            } else {
                format!("{} · {total} h", about(total))
            },
        },
        version,
        built,
        lock_note,
        missing: (facts.goal.to_owned(), missing(states, &facts.origins)),
        tree,
        order: (!open.is_empty()).then(|| {
            let shorts: Vec<&str> = open.iter().map(|x| x.step.short.as_str()).collect();
            (shorts.join(" → "), note)
        }),
        groups: vec![group(1, "Tier 1 · Foundations"), group(2, "Tier 2 · Core")],
        start_here: open.first().and_then(|x| {
            let s = x.step.skill.as_ref()?;
            Some((x.step.skill_id, x.step.short.clone(), s.why.clone()))
        }),
        review,
        addable: if complete { Vec::new() } else { addable },
    }
}
