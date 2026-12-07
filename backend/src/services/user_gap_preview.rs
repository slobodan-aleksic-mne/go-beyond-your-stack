//! `UserGapPreviewService`: what a gap add or remove would do to the built path (route 44),
//! shown before the user approves it. Nothing is written; before the path is built there is
//! nothing to approve.

use std::sync::Arc;

use crate::domain::stack_plan::edits::GapEdit;
use crate::domain::user_gap_preview::{PathChange, path_change};
use crate::domain::{SkillId, UserId};
use crate::services::ServiceResult;
use crate::services::user_gap_item::{GapAdd, UserGapItemService, refused};

/// The edit to preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GapChange {
    /// Add a skill.
    Add(GapAdd),
    /// Remove a skill.
    Remove(SkillId),
}

/// The gap preview use case.
#[derive(Debug)]
pub struct UserGapPreviewService {
    gap: Arc<UserGapItemService>,
}

impl UserGapPreviewService {
    /// A service over the gap use cases.
    #[must_use]
    pub fn new(gap: Arc<UserGapItemService>) -> Self {
        Self { gap }
    }

    /// The change `change` would make; `None` before the path is built. The same 404, 409 and
    /// 422 as the edit itself.
    pub async fn create(
        &self,
        user: UserId,
        change: &GapChange,
    ) -> ServiceResult<Option<PathChange>> {
        let journey = self.gap.journeys().open(user).await?;
        if !journey.is_built() {
            return Ok(None);
        }
        let state = journey.gap_state();
        let (edits, add, name) = match change {
            GapChange::Add(add) => {
                let adding = self.gap.adding(&journey, add, true).await?;
                (adding.edits, true, adding.name)
            }
            GapChange::Remove(skill) => {
                let name = state.remove(*skill).map_err(refused)?;
                (vec![GapEdit::Remove(*skill)], false, name)
            }
        };
        let mut next = journey.edits.clone();
        for e in edits {
            next.apply(&e);
        }
        let after = journey.steps_with(&next);
        let change = (add, name.as_str());
        Ok(Some(path_change(
            &journey.steps,
            &after,
            journey.done,
            journey.version(),
            change,
            journey.per_week,
        )))
    }
}
