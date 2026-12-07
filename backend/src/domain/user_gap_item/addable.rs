//! The skills the gap offers to add.

use std::collections::HashSet;

use crate::domain::SkillId;
use crate::domain::stack_plan::StackPlan;
use crate::domain::stack_plan::edits::GapEdits;
use crate::domain::stack_plan::fit::Have;

/// Skills the gap offers: the plan's extras not added or held, then plan skills the user removed.
#[must_use]
pub fn addable(base: &StackPlan, edits: &GapEdits, have: &Have) -> Vec<(SkillId, String)> {
    let taken: HashSet<SkillId> = edits
        .added
        .iter()
        .map(|a| a.skill_id)
        .chain(have.iter().copied())
        .collect();
    let extras = base.extras.iter().map(|x| (x.skill_id, x.name.clone()));
    let back = base
        .skills
        .iter()
        .filter(|s| edits.removed.contains(&s.skill_id))
        .map(|s| (s.skill_id, s.name.clone()));
    extras
        .chain(back)
        .filter(|(id, _)| !taken.contains(id))
        .collect()
}
