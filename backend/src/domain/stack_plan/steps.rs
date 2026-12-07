//! A plan as path steps: the skills in order, the capstone after every Tier 2 skill, and skills
//! added after the path was finished after it.

use std::collections::HashMap;
use std::hash::BuildHasher;

use super::{PlanSkill, StackPlan};
use crate::domain::SkillId;

/// XP per study hour.
pub const XP_PER_HOUR: u32 = 10;

/// One step of a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// The plan id ("ecto"; the capstone's id).
    pub id: String,
    /// The skill a completion is stored for.
    pub skill_id: SkillId,
    /// "Ecto: schemas, migrations, queries".
    pub name: String,
    /// "Ecto"; "the capstone".
    pub short: String,
    /// 1, 2, or 3 for the capstone.
    pub tier: u8,
    /// Study hours (0 for the capstone).
    pub hours: u16,
    /// The level the step aims for.
    pub target: u8,
    /// Plan ids learned before it.
    pub needs: Vec<String>,
    /// The plan skill; `None` for the capstone.
    pub skill: Option<PlanSkill>,
}

impl Step {
    /// XP the step gives.
    #[must_use]
    pub fn xp(&self) -> u32 {
        u32::from(self.hours) * XP_PER_HOUR
    }
}

/// The steps of `plan`.
#[must_use]
pub fn steps_of(plan: &StackPlan) -> Vec<Step> {
    let of = |s: &PlanSkill| Step {
        id: s.id.clone(),
        skill_id: s.skill_id,
        name: s.name.clone(),
        short: s.short.clone(),
        tier: s.tier,
        hours: s.hours,
        target: s.target,
        needs: s.needs.clone(),
        skill: Some(s.clone()),
    };
    let core = plan
        .skills
        .iter()
        .filter(|s| s.tier == 2 && !s.after_capstone);
    let c = &plan.capstone;
    let capstone = Step {
        id: c.id.clone(),
        skill_id: c.skill_id,
        name: c.name.clone(),
        short: "the capstone".into(),
        tier: 3,
        hours: 0,
        target: 3,
        needs: core.map(|s| s.id.clone()).collect(),
        skill: None,
    };
    let (late, early): (Vec<&PlanSkill>, Vec<&PlanSkill>) =
        plan.skills.iter().partition(|s| s.after_capstone);
    early
        .into_iter()
        .map(of)
        .chain([capstone])
        .chain(late.into_iter().map(of))
        .collect()
}

/// How many steps are done: the leading steps whose skill reached the step's target.
#[must_use]
pub fn done_count<S: BuildHasher>(steps: &[Step], reached: &HashMap<SkillId, u8, S>) -> usize {
    steps
        .iter()
        .take_while(|s| reached.get(&s.skill_id).is_some_and(|l| *l >= s.target))
        .count()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::domain::stack_plan::tests::{plan, skill};

    /// a (tier 1) → b → c (tier 2), then capstone, then late (after the capstone).
    pub(crate) fn sample() -> Vec<Step> {
        let mut a = skill("a", &[]);
        a.tier = 1;
        let late = PlanSkill {
            after_capstone: true,
            ..skill("late", &[])
        };
        steps_of(&plan(vec![a, skill("b", &["a"]), late, skill("c", &["b"])]))
    }

    #[test]
    fn the_capstone_needs_every_tier_2_step_and_late_skills_follow_it() {
        let steps = sample();
        let ids: Vec<_> = steps.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["a", "b", "c", "capstone", "late"]);
        assert_eq!(steps[3].needs, ["b", "c"]);
        assert_eq!(
            (steps[3].tier, steps[3].hours, steps[3].skill.is_none()),
            (3, 0, true)
        );
        assert_eq!(steps[0].xp(), 80);
    }

    #[test]
    fn steps_are_done_while_the_level_reached_meets_their_target() {
        let steps = sample();
        let reached = HashMap::from([
            (steps[0].skill_id, 3),
            (steps[1].skill_id, 2),
            (steps[2].skill_id, 5),
        ]);
        assert_eq!(
            done_count(&steps, &reached),
            1,
            "b is below its target, so c waits"
        );
        assert_eq!(done_count(&steps, &HashMap::new()), 0);
    }
}
