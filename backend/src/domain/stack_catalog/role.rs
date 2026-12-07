//! `seed/role_skills.json` resolved against the graph: what each job title adds to a stack.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::{CatalogError, unknown};
use crate::domain::graph::SkillGraph;
use crate::domain::stack_plan::role::RoleSkill;
use crate::domain::stack_plan::{Exercise, Resource};

/// `role_skills.json` (its `about` text is ignored).
#[derive(Debug, Clone, Deserialize)]
pub struct RoleFile {
    /// What each skill's step holds, by skill name.
    pub skills: BTreeMap<String, RoleStep>,
    /// Each job title's skills, most important first.
    pub roles: BTreeMap<String, Vec<RoleNeed>>,
}

/// A role skill's step.
#[derive(Debug, Clone, Deserialize)]
pub struct RoleStep {
    /// Study hours.
    pub hours: u16,
    /// Its exercise.
    pub exercise: Exercise,
    /// One curated link.
    pub resource: Resource,
}

/// A skill a title needs.
#[derive(Debug, Clone, Deserialize)]
pub struct RoleNeed {
    /// The skill's name.
    pub skill: String,
    /// Why the role needs it.
    pub reason: String,
}

/// The role skills of every title in `titles`; a title with no entry, a skill the graph lacks
/// or one with no step is an error.
pub(super) fn roles(
    graph: &SkillGraph,
    file: &RoleFile,
    titles: &[String],
) -> Result<BTreeMap<String, Vec<RoleSkill>>, CatalogError> {
    let skill = |need: &RoleNeed| {
        let node = graph.named(&need.skill);
        let step = file.skills.get(&need.skill);
        let (node, step) = node.zip(step).ok_or_else(|| unknown(&need.skill))?;
        Ok(RoleSkill {
            skill_id: node.id,
            reason: need.reason.clone(),
            hours: step.hours,
            exercise: step.exercise.clone(),
            resource: step.resource.clone(),
        })
    };
    let role = |title: &String| {
        let needs = file.roles.get(title);
        let needs = needs.ok_or_else(|| CatalogError(format!("no skills for role {title}")))?;
        let skills = needs.iter().map(skill).collect::<Result<_, _>>()?;
        Ok((title.clone(), skills))
    };
    titles.iter().map(role).collect()
}
