//! What adding a skill to the gap writes: its missing parents first, then the skill; a plan
//! skill removed before the path was built comes back as it was.

use super::{GapAdd, UserGapItemService, refused};
use crate::domain::stack_plan::edits::{AddedSkill, GapEdit};
use crate::domain::validation::{FieldErrors, NAME_MAX, one_line};
use crate::domain::{SkillId, SkillSource};
use crate::services::journey::Journey;
use crate::services::{ServiceError, ServiceResult};

/// What an add writes, and the skill it is reported with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adding {
    /// The edits, parents first.
    pub edits: Vec<GapEdit>,
    /// The skill asked for.
    pub skill: SkillId,
    /// Its name.
    pub name: String,
}

impl UserGapItemService {
    /// The edits that add `add` (its missing parents first) to the open goal's gap. A dry run
    /// (`dry`) never stores a new custom skill; its draft is stored only with the edits.
    pub async fn adding(
        &self,
        journey: &Journey,
        add: &GapAdd,
        dry: bool,
    ) -> ServiceResult<Adding> {
        let graph = &journey.graph;
        let (skill, name, custom) = match add {
            GapAdd::Skill(id) => {
                let node = graph.get(*id).ok_or(ServiceError::NotFound("skill"))?;
                (*id, node.name.clone(), None)
            }
            GapAdd::Custom(name, custom) => {
                let mut errors = FieldErrors::default();
                errors.text("name", name, NAME_MAX);
                errors.finish()?;
                let name = one_line(name);
                let node = graph.named(&name);
                // A name the graph knows is that skill; only a custom one keeps a draft.
                let custom = match node.filter(|n| n.source != SkillSource::Custom) {
                    Some(_) => None,
                    None => self.custom_draft(journey, &name, custom).await?,
                };
                let id = match node {
                    Some(node) => node.id,
                    None if dry => SkillId::new_custom(),
                    None => {
                        let skills = &self.journeys.skills;
                        skills.find_or_create_custom(&name, journey.user.id).await?
                    }
                };
                (id, name, custom)
            }
        };
        let state = journey.gap_state();
        let mut have = journey.have.clone();
        have.extend(journey.trail.all().iter().map(|s| s.skill_id));
        let mut edits = Vec::new();
        for id in graph
            .parents_to_learn(skill, &have, &journey.have)
            .into_iter()
            .chain([skill])
        {
            let label = graph
                .get(id)
                .map_or_else(|| name.clone(), |n| n.name.clone());
            let restore = !state.built
                && journey.edits.removed.contains(&id)
                && journey.base.skills.iter().any(|s| s.skill_id == id);
            if restore {
                edits.push(GapEdit::Restore(id));
                continue;
            }
            let after_capstone = state.add(id, &label, false).map_err(refused)?;
            edits.push(GapEdit::Add(Box::new(AddedSkill {
                skill_id: id,
                name: label,
                after_capstone,
                reason: (journey.suggestions.iter())
                    .find(|s| s.skill_id == id)
                    .map(|s| s.reason.clone()),
                custom: if id == skill { custom.clone() } else { None },
            })));
        }
        Ok(Adding { edits, skill, name })
    }
}
