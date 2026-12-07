//! DTOs for `GET /api/v1/users/{user_id}/skill-options` (route 25).

use serde::Deserialize;

use crate::api::dto::skill::SkillOption;
use crate::api::paging::Page;

/// `?for=`, next to the paging parameters: where the skill goes (none for Profile).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct UserSkillOptionQuery {
    /// Where the skill goes.
    #[serde(rename = "for")]
    pub purpose: Option<String>,
}

/// A page of skill options for one user.
pub type UserSkillOptionPage = Page<SkillOption>;
