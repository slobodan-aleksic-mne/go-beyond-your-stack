//! Handlers for `/api/v1/users/{user_id}/paths/{path_id}/badges` (route 49).

use axum::extract::State;
use uuid::Uuid;

use crate::api::dto::path_badge::PathBadgeList;
use crate::api::extract::{Json, Path, UserParam};
use crate::domain::UserPathId;
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET …/paths/{path_id}/badges`: one path's badges, for the profile's badge dialog.
pub async fn list_path_badges(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, path)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<PathBadgeList>> {
    let badges = state.path_badge.list(user, UserPathId(path)).await?;
    Ok(Json(badges.into()))
}
