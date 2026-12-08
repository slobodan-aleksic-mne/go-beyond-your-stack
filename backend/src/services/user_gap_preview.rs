//! `UserGapPreviewService`: what a gap add or remove would do to the built path (route 44),
//! shown before the user approves it. Nothing is written; before the path is built there is
//! nothing to approve.

use std::sync::Arc;

use crate::domain::stack_plan::edits::GapEdit;
use crate::domain::user_gap_item::GapMove;
use crate::domain::{SkillId, UserId};
use crate::services::ServiceResult;
use crate::services::user_gap_item::{GapAdd, UserGapItemService, refused};
use crate::views::user_gap_preview::{PathChange, path_change};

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
        let (edits, kind, name) = match change {
            GapChange::Add(add) => {
                let adding = self.gap.adding(&journey, add, true).await?;
                (adding.edits, GapMove::Add, adding.name)
            }
            GapChange::Remove(skill) => {
                let name = state.remove(*skill).map_err(refused)?;
                (vec![GapEdit::Remove(*skill)], GapMove::Remove, name)
            }
        };
        Ok(Some(path_change(
            &journey.trail,
            &journey.trail_after(&edits),
            journey.version(),
            (kind, &name),
            journey.per_week,
        )))
    }
}
