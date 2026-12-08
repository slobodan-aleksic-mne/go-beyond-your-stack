//! A plan as path steps: the skills in order, then the capstone, which
//! needs every Tier 2 skill.

use super::{PlanSkill, StackPlan};
use crate::domain::{SkillId, StudyTime};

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
    /// Its study time.
    #[must_use]
    pub fn time(&self) -> StudyTime {
        StudyTime::from_hours(u32::from(self.hours))
    }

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
    let core = plan.skills.iter().filter(|s| s.tier == 2);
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
    plan.skills.iter().map(of).chain([capstone]).collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::domain::stack_plan::tests::{plan, skill};

    /// a (tier 1) → b → c (tier 2), d (tier 2, needs nothing), then the capstone.
    pub(crate) fn sample() -> Vec<Step> {
        let mut a = skill("a", &[]);
        a.tier = 1;
        let (b, c) = (skill("b", &["a"]), skill("c", &["b"]));
        steps_of(&plan(vec![a, b, c, skill("d", &[])]))
    }

    #[test]
    fn the_capstone_comes_last_and_needs_every_tier_2_step() {
        let steps = sample();
        let ids: Vec<_> = steps.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["a", "b", "c", "d", "capstone"]);
        assert_eq!(steps[4].needs, ["b", "c", "d"]);
        assert_eq!(
            (steps[4].tier, steps[4].hours, steps[4].skill.is_none()),
            (3, 0, true)
        );
        assert_eq!(steps[0].xp(), 80);
    }
}
