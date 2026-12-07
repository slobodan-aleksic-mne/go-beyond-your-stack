//! A skill the user added to the gap as a plan step: where the skill graph places it and the
//! notes it gets.

use std::collections::HashMap;

use super::edits::AddedSkill;
use super::fit::Have;
use super::graph_step::step;
use super::{PlanSkill, StackPlan};
use crate::domain::graph::{Category, SkillGraph};
use crate::domain::user_custom_skill_draft::CustomDetails;
use crate::domain::{SkillId, SkillKind, SkillSource};

/// The study hours of an added skill the plan knows nothing about.
const ADDED_HOURS: u16 = 4;

/// Where an added skill goes: its tier and the plan ids it needs.
pub(super) fn place(
    graph: &SkillGraph,
    added: &AddedSkill,
    in_plan: &HashMap<SkillId, String>,
    have: &Have,
    basics: &[String],
) -> (u8, Vec<String>) {
    let id = added.skill_id;
    // A custom skill builds on its draft's prerequisites: those in the plan come first, and
    // one the user has needs nothing.
    let prerequisites = added.custom.as_ref().map(|d| &d.details.prerequisites);
    if let Some(prerequisites) = prerequisites.filter(|p| !p.is_empty()) {
        let needs: Vec<String> = (prerequisites.iter())
            .filter_map(|p| in_plan.get(&p.skill_id).cloned())
            .collect();
        let owned = prerequisites.iter().any(|p| have.contains(&p.skill_id));
        if !needs.is_empty() || owned {
            return (2, needs);
        }
    }
    let node = graph.get(id);
    if node.is_some_and(|n| n.kind == SkillKind::Language) {
        return (1, Vec::new());
    }
    if node.is_some_and(|n| n.source != SkillSource::Custom) {
        for parent in graph.ancestors(id).into_iter().rev() {
            if let Some(plan_id) = in_plan.get(&parent) {
                return (2, vec![plan_id.clone()]);
            }
            if have.contains(&parent) {
                return (2, Vec::new());
            }
        }
    }
    (2, basics.to_vec())
}

/// The plan step of an added skill: a removed plan skill comes back with its notes; any
/// other gets generic notes and its curated link, if the plan lists one.
pub(super) fn added_step(base: &StackPlan, graph: &SkillGraph, added: &AddedSkill) -> PlanSkill {
    if let Some(core) = base.skills.iter().find(|s| s.skill_id == added.skill_id) {
        return core.clone();
    }
    let category = graph.category(added.skill_id);
    let mut skill = step(
        &added.skill_id.0.to_string(),
        added.skill_id,
        &added.name,
        category,
    );
    if let Some(custom) = &added.custom {
        return custom_step(skill, &added.name, &custom.details);
    }
    skill.hours = ADDED_HOURS;
    let why = added.reason.clone();
    skill.why = why.unwrap_or_else(|| "You added it to this goal.".into());
    let target = &base.target;
    skill.transfer = format!(
        "Learn {} for {target}: start from the official docs, then use it in one endpoint of your project.",
        added.name
    );
    skill.template = format!(
        "{}: follow the official docs, then use it in one endpoint.",
        added.name
    );
    skill.exercise.prompt = format!(
        "Use {} in one endpoint of your {target} project.",
        added.name
    );
    skill.exercise.items[0] = format!("{} is set up in the project", added.name);
    skill.exercise.items[1] = "One endpoint uses it".into();
    if category == Category::Custom {
        skill.new_concept = Some(
            "A custom skill: saved to your graph and placed after the language basics.".into(),
        );
    }
    if let Some(extra) = base.extras.iter().find(|x| x.skill_id == added.skill_id) {
        skill.hours = extra.hours;
        skill.resources.extend(extra.resource.clone());
    }
    skill
}

/// The step of a custom skill, built from its draft: hours, notes and the checklist as the
/// exercise.
fn custom_step(mut skill: PlanSkill, name: &str, custom: &CustomDetails) -> PlanSkill {
    skill.hours = u16::from(custom.hours);
    skill.why.clone_from(&custom.description);
    skill.transfer.clone_from(&custom.transfer_note);
    skill.template.clone_from(&custom.transfer_note);
    skill.exercise.prompt = format!("Work through the checklist for {name}.");
    skill.exercise.items.clone_from(&custom.checklist);
    skill.new_concept = Some(
        "A custom skill: saved to your graph and placed after what its draft builds on.".into(),
    );
    skill
}
