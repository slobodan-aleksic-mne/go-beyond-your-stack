//! DTOs for `GET /api/v1/goal-roles` (route 6).

use crate::api::dto::job_title::SelectOption;
use crate::api::paging::Page;

/// A page of goal roles.
pub type GoalRolePage = Page<SelectOption>;
