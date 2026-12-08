//! What one path taught, from the version saved at the time and the levels reached: a later
//! change to the profile, or another finished path, never takes a skill away. (The badge for
//! carry-over counts the home skills the user has now.)

use std::collections::HashMap;

use crate::domain::SkillId;
use crate::domain::graph::SkillGraph;
use crate::domain::stack_plan::fit::{Have, for_user, with_profile};
use crate::domain::stack_plan::graph_step::step;
use crate::domain::stack_plan::steps::{Step, steps_of};
use crate::domain::stack_plan::{PlanSkill, StackPlan, Trail};

/// A saved path: its plan and its steps with the finished ones first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taught {
    /// The goal's plan with exactly the saved steps; carry-over only from skills in `have`.
    pub plan: StackPlan,
    /// The steps, finished ones first.
    pub trail: Trail,
}

/// What the path saved as `saved` (its steps' skills, in order) on `base` taught a user with
/// `have` on their profile, who `reached` these levels.
#[must_use]
#[allow(
    clippy::implicit_hasher,
    reason = "the caller holds the plans' `Have` set and plain levels"
)]
pub fn taught(
    base: &StackPlan,
    saved: &[SkillId],
    graph: &SkillGraph,
    have: &Have,
    reached: &HashMap<SkillId, u8>,
) -> Taught {
    let mut plan = if base.from_graph {
        base.clone()
    } else {
        with_profile(&for_user(base, have), have)
    };
    let known = std::mem::take(&mut plan.skills);
    plan.skills = (saved.iter().filter(|id| **id != plan.capstone.skill_id))
        .filter_map(|id| {
            let from_plan = known.iter().find(|s| s.skill_id == *id).cloned();
            // One the user added: the plan does not know it.
            let added = || -> Option<PlanSkill> {
                let name = &graph.get(*id)?.name;
                Some(step(&id.0.to_string(), *id, name, graph.category(*id)))
            };
            from_plan.or_else(added)
        })
        .collect();
    let is_done = |s: &Step| reached.get(&s.skill_id).is_some_and(|l| *l >= s.target);
    let (mut steps, open): (Vec<Step>, Vec<Step>) = steps_of(&plan).into_iter().partition(is_done);
    let done = steps.len();
    steps.extend(open);
    let trail = Trail::new(steps, done);
    Taught { plan, trail }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::graph::lookup::tests::graph;
    use crate::domain::stack_plan::tests::{plan, skill};

    #[test]
    fn the_saved_steps_count_whatever_the_profile_holds_now() {
        let (g, id) = graph();
        let base = plan(vec![skill("a", &[]), skill("b", &["a"]), skill("c", &[])]);
        let of = |i: usize| base.skills[i].skill_id;
        // "c" was not on this path, Git was added, and one skill is gone from the graph.
        let gone = SkillId::new_custom();
        let saved = [of(0), of(1), id("Git"), gone, base.capstone.skill_id];
        let reached = HashMap::from([(of(1), 3), (id("Git"), 3), (of(0), 2)]);
        let have = Have::from([of(1)]);
        let path = taught(&base, &saved, &g, &have, &reached);
        let names: Vec<&str> = path.trail.all().iter().map(|s| s.name.as_str()).collect();
        assert_eq!(
            (path.trail.done(), &names[..3]),
            (2, &["b", "Git", "a"][..])
        );
        assert_eq!(path.trail.all().len(), 4, "the capstone too");
        let built = StackPlan {
            from_graph: true,
            ..base.clone()
        };
        let same = taught(&built, &saved, &g, &have, &reached);
        assert_eq!(same.trail.done(), 2);
    }
}
