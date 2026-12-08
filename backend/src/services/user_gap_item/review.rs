//! Review decisions on a project's suggestions (route 42).

use super::{GapAdd, UserGapItemService, refused};
use crate::domain::project_skill::ReviewStatus;
use crate::domain::stack_plan::edits::GapEdit;
use crate::domain::user_gap_item::GapMove;
use crate::domain::validation::FieldErrors;
use crate::domain::{SkillId, UserId};
use crate::services::ServiceResult;

impl UserGapItemService {
    /// Sets the review of `skill` to `to`; returns the confirmation. Approving adds the skill to
    /// the gap (any skill can be approved into it); rejecting an approved one, or putting it
    /// back up for review, takes it out again like a removal (the parents that came
    /// with it stay, and the confirmation says so). Sending a decision twice changes
    /// nothing. 422 for a skill that was never suggested.
    pub async fn update(
        &self,
        user: UserId,
        skill: SkillId,
        to: ReviewStatus,
        seen: Option<u32>,
    ) -> ServiceResult<String> {
        let journey = self.journeys.open(user).await?;
        let found = journey.suggestions.iter().find(|s| s.skill_id == skill);
        if let Some(same) = found.filter(|s| s.status == to) {
            return Ok(format!("{} is already {}", same.name, to.as_str()));
        }
        if to == ReviewStatus::Approved {
            return Ok(self.create(user, &GapAdd::Skill(skill), seen).await?.1);
        }
        let state = journey.gap_state();
        state.seen(seen).map_err(refused)?;
        let Some(item) = found else {
            let mut errors = FieldErrors::default();
            errors.add("status", "Nothing in this gap waits for review.");
            return Err(errors.into());
        };
        let edits = [GapEdit::Review(skill, to)];
        if item.status == ReviewStatus::Approved {
            let name = state.remove(skill).map_err(refused)?;
            let saved = self
                .paths
                .replan(&journey, &edits, GapMove::Remove, &name)
                .await?;
            let parents = journey.graph.ancestors(skill);
            let stay: Vec<&str> = (journey.edits.added.iter())
                .filter(|a| parents.contains(&a.skill_id))
                .map(|a| a.name.as_str())
                .collect();
            if stay.is_empty() {
                return Ok(saved);
            }
            return Ok(format!("{saved}. Still in your gap: {}", stay.join(", ")));
        }
        let (goal, version) = (journey.goal.id, journey.version());
        let items = &self.journeys.gap_items;
        items.save(user, goal, &edits, None, version).await?;
        Ok(match to {
            ReviewStatus::Suggested => format!("{} is back for review", item.name),
            _ => format!("{} is {}", item.name, to.as_str()),
        })
    }
}
