//! The tree's left side: home skills that carry over, the rest of the home stack, plan skills
//! the user already has and the tools under their language.

use std::collections::HashSet;

use super::TreeInput;
use crate::domain::SkillId;
use crate::domain::skill_tree::{NodeState, TreeNode};
use crate::domain::stack_plan::content::KnownSkill;

/// Who stands on the left, in order.
#[derive(Debug, Clone)]
pub struct Left<'a> {
    /// Home skills a plan skill carries over from.
    pub homes: Vec<SkillId>,
    /// The rest of the home stack the user has.
    pub own: Vec<SkillId>,
    /// Plan skills the user already has.
    pub known: Vec<&'a KnownSkill>,
    /// Tier 1 steps that need nothing; fed by the language when there is no carry-over.
    pub roots: Vec<SkillId>,
    /// The known language.
    pub lang: Option<SkillId>,
    /// Profile skills under that language the plan does not show.
    pub tools: Vec<SkillId>,
}

/// A node on the left.
fn have(id: SkillId, name: String, caption: String, row: usize, unlocks: Vec<SkillId>) -> TreeNode {
    TreeNode {
        id,
        name,
        caption,
        state: NodeState::Have,
        column: 0,
        row,
        needs: Vec::new(),
        unlocks,
    }
}

impl<'a> Left<'a> {
    /// The left side of `input`; `name` names a graph skill.
    pub fn of(input: &TreeInput<'a>, name: &impl Fn(SkillId) -> String) -> Self {
        let (plan, levels) = (input.plan, input.levels);
        let mut homes: Vec<SkillId> = Vec::new();
        for h in plan.skills.iter().filter_map(|s| s.home_id) {
            if !homes.contains(&h) {
                homes.push(h);
            }
        }
        let own: Vec<SkillId> = (input.home.iter())
            .filter(|id| levels.contains_key(id) && !homes.contains(id))
            .copied()
            .collect();
        let known: Vec<&KnownSkill> = (plan.known.iter())
            .filter(|k| !homes.contains(&k.skill_id) && !own.contains(&k.skill_id))
            .collect();
        let roots = if homes.is_empty() {
            (input.states.iter())
                .filter(|x| x.step.tier == 1 && x.step.needs.is_empty())
                .map(|x| x.step.skill_id)
                .collect()
        } else {
            Vec::new()
        };
        let lang = (known.iter().map(|k| k.skill_id)).find(|id| input.languages.contains(id));
        let mut shown: HashSet<SkillId> = homes.iter().chain(&own).copied().collect();
        shown.extend(known.iter().map(|k| k.skill_id));
        shown.extend(input.states.iter().map(|x| x.step.skill_id));
        let mut tools: Vec<SkillId> = lang.map_or_else(Vec::new, |l| {
            let only = HashSet::from([l]);
            (levels.keys())
                .filter(|id| {
                    !shown.contains(id) && input.lineage.nearest_in(**id, &only) == Some(l)
                })
                .copied()
                .collect()
        });
        tools.sort_by_key(|id| name(*id));
        Self {
            homes,
            own,
            known,
            roots,
            lang,
            tools,
        }
    }

    /// How many rows the left side fills.
    pub fn len(&self) -> usize {
        self.homes.len() + self.own.len() + self.known.len() + self.tools.len()
    }

    /// Its nodes, top to bottom.
    pub fn nodes(&self, input: &TreeInput<'_>, name: &impl Fn(SkillId) -> String) -> Vec<TreeNode> {
        let level = |id: &SkillId| input.levels.get(id).copied().unwrap_or(3);
        let mut nodes: Vec<TreeNode> = (self.homes.iter().enumerate())
            .map(|(row, h)| {
                let unlocks = (input.plan.skills.iter())
                    .filter(|s| s.home_id == Some(*h))
                    .map(|s| s.skill_id)
                    .collect();
                let caption = format!("Level {} · carries over", level(h));
                have(*h, name(*h), caption, row, unlocks)
            })
            .collect();
        let start = self.homes.len();
        nodes.extend(self.own.iter().enumerate().map(|(i, id)| {
            let caption = format!("Level {} · your stack", level(id));
            have(*id, name(*id), caption, start + i, Vec::new())
        }));
        let start = start + self.own.len();
        let known = (self.known.iter().map(|k| (k.skill_id, k.name.clone())))
            .chain(self.tools.iter().map(|id| (*id, name(*id))));
        nodes.extend(known.enumerate().map(|(i, (id, label))| {
            let caption = input.levels.get(&id).map_or_else(
                || "Already learned".to_owned(),
                |l| format!("Level {l} · you have it"),
            );
            let unlocks = if Some(id) == self.lang {
                self.roots.clone()
            } else {
                Vec::new()
            };
            have(id, label, caption, start + i, unlocks)
        }));
        nodes
    }
}
