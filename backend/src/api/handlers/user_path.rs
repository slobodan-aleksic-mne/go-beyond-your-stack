//! Handlers for `/api/v1/users/{user_id}/paths` (routes 45–48).

use axum::extract::State;
use uuid::Uuid;

use crate::api::dto::user_path::{
    UserPath, UserPathItem, UserPathList, UserPathSeen, UserPathUpdate,
};
use crate::api::extract::{Created, Json, Path, UserParam};
use crate::domain::UserPathId;
use crate::domain::validation::FieldErrors;
use crate::error::ApiResult;
use crate::services::ServiceError;
use crate::state::AppState;

/// `GET /api/v1/users/{user_id}/paths`: the current goal's versions, the latest active.
pub async fn list_user_paths(
    State(state): State<AppState>,
    UserParam(user): UserParam,
) -> ApiResult<Json<UserPathList>> {
    let versions = state.user_path.list(user).await?;
    let last = versions.last().map(|v| v.id);
    let items = versions
        .into_iter()
        .map(|v| UserPathItem {
            id: v.id.0,
            version_number: v.number,
            is_active: Some(v.id) == last,
        })
        .collect();
    Ok(Json(UserPathList { items }))
}

/// `POST /api/v1/users/{user_id}/paths`: builds version 1 from the gap (201).
pub async fn create_user_path(
    State(state): State<AppState>,
    UserParam(user): UserParam,
) -> ApiResult<Created<UserPath>> {
    let page = state.user_path.create(user).await?;
    Ok(Created {
        location: format!("/api/v1/users/{}/paths/{}", user.0, page.version.id.0),
        body: page.into(),
    })
}

/// `GET /api/v1/users/{user_id}/paths/{path_id}`: the path as Path shows it.
pub async fn get_user_path(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, path)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<UserPath>> {
    Ok(Json(
        state
            .user_path
            .page(user, Some(UserPathId(path)))
            .await?
            .into(),
    ))
}

/// `PATCH /api/v1/users/{user_id}/paths/{path_id}` `{ isChangeSeen: true }`: the change is seen.
pub async fn update_user_path(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, path)): Path<(Uuid, Uuid)>,
    Json(body): Json<UserPathUpdate>,
) -> ApiResult<Json<UserPathSeen>> {
    if !body.is_change_seen {
        let mut errors = FieldErrors::default();
        errors.add("isChangeSeen", "A change can only be marked as seen.");
        return Err(ServiceError::Invalid(errors).into());
    }
    state.user_path.see(user, UserPathId(path)).await?;
    Ok(Json(UserPathSeen {
        id: path,
        is_change_seen: true,
    }))
}
