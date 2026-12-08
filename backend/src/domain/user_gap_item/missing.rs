//! The plain list of the skills missing for the goal, in learning order: what each one is, how
//! far to go, how long it takes and where it comes from.

use std::collections::{HashMap, HashSet};

use crate::domain::SkillId;
use crate::domain::project_skill::ProjectSkill;
use crate::domain::stack_plan::states::{StepState, StepStatus};

/// One missing skill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingSkill {
    /// The skill.
    pub skill_id: SkillId,
    /// Its name.
    pub name: String,
    /// The level the user starts from (0 for none).
    pub from: u8,
    /// The level the goal needs.
    pub to: u8,
    /// Study hours.
    pub hours: u16,
    /// "Elixir / Phoenix", "Backend Engineer", "Your project" or "Added by you".
    pub origin: String,
}

/// Where a goal's skills come from.
#[derive(Debug, Clone, Copy)]
pub struct Origins<'a> {
    /// "Elixir / Phoenix".
    pub stack: &'a str,
    /// The skills of the stack's own plan.
    pub in_stack: &'a HashSet<SkillId>,
    /// "Backend Engineer" for a role goal.
    pub role: Option<&'a str>,
    /// The levels reached on any path: a skill done elsewhere is not missing here.
    pub reached: &'a HashMap<SkillId, u8>,
    /// What was suggested for a project goal.
    pub suggestions: &'a [ProjectSkill],
}

impl Origins<'_> {
    /// Where `skill` comes from; `added` by the user.
    fn of(&self, skill: SkillId, added: bool) -> String {
        let suggested = self.suggestions.iter().any(|s| s.skill_id == skill);
        match (added, self.role) {
            (true, _) if suggested => "Your project".into(),
            (true, _) => "Added by you".into(),
            (false, Some(role)) if !self.in_stack.contains(&skill) => role.into(),
            (false, _) => self.stack.into(),
        }
    }
}

/// The skills in `states` still to learn (finished ones and the capstone are not missing).
#[must_use]
pub fn missing(states: &[StepState], origins: &Origins<'_>) -> Vec<MissingSkill> {
    (states.iter())
        .filter(|x| x.status != StepStatus::Done)
        .filter(|x| (origins.reached.get(&x.step.skill_id)).is_none_or(|l| *l < x.step.target))
        .filter_map(|x| {
            let skill = x.step.skill.as_ref()?;
            Some(MissingSkill {
                skill_id: x.step.skill_id,
                name: x.step.name.clone(),
                from: skill.base,
                to: x.step.target,
                hours: x.step.hours,
                origin: origins.of(x.step.skill_id, skill.added),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::project_skill::ReviewStatus;
    use crate::domain::stack_plan::states::states_of;
    use crate::domain::stack_plan::steps::steps_of;
    use crate::domain::stack_plan::tests::{plan, skill};
    use crate::domain::stack_plan::{PlanSkill, Trail};
    use crate::domain::stack_suggestion::SuggestionSource;

    #[test]
    fn each_open_skill_says_where_it_comes_from() {
        let added = |id: &str| PlanSkill {
            added: true,
            ..skill(id, &[])
        };
        let skills = ["done", "stack", "role"].map(|id| skill(id, &[]));
        let plan = plan(
            [
                &skills[..],
                &[added("project"), added("own"), skill("elsewhere", &[])],
            ]
            .concat(),
        );
        let id = |i: usize| plan.skills[i].skill_id;
        let suggestions = [ProjectSkill {
            skill_id: id(3),
            name: "project".into(),
            reason: "Needed.".into(),
            source: SuggestionSource::Ai,
            status: ReviewStatus::Approved,
        }];
        let in_stack = HashSet::from([id(0), id(1)]);
        let mut origins = Origins {
            stack: "Elixir",
            in_stack: &in_stack,
            role: Some("Tech Lead"),
            reached: &HashMap::from([(id(5), 3), (id(1), 2)]),
            suggestions: &suggestions,
        };
        let states = states_of(&Trail::new(steps_of(&plan), 1), false);
        let list = missing(&states, &origins);
        let shown: Vec<_> = (list.iter())
            .map(|m| (m.name.as_str(), m.origin.as_str()))
            .collect();
        assert_eq!(
            shown,
            [
                ("stack", "Elixir"),
                ("role", "Tech Lead"),
                ("project", "Your project"),
                ("own", "Added by you")
            ]
        );
        assert_eq!((list[0].from, list[0].to, list[0].hours), (0, 3, 8));
        origins.role = None;
        assert_eq!(missing(&states, &origins)[1].origin, "Elixir");
    }
}
