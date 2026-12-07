//! Handlers for `/api/v1/users/{user_id}/gap-previews` (route 44).

use axum::extract::State;

use crate::api::dto::user_gap_preview::{UserGapPreview, UserGapPreviewCreate};
use crate::api::extract::{Json, UserParam};
use crate::error::ApiResult;
use crate::services::ServiceError;
use crate::state::AppState;

/// `POST /api/v1/users/{user_id}/gap-previews`: what an add or remove would do to the built
/// path; null before the path is built. Nothing is written.
pub async fn create_user_gap_preview(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Json(body): Json<UserGapPreviewCreate>,
) -> ApiResult<Json<Option<UserGapPreview>>> {
    let change = state
        .user_gap_preview
        .create(user, &body.change().map_err(ServiceError::Invalid)?)
        .await?;
    Ok(Json(change.map(UserGapPreview::from)))
}
