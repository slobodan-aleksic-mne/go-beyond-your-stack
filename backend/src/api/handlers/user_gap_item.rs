//! Handlers for `/api/v1/users/{user_id}/gap-items` (routes 40–43).

use axum::extract::State;
use uuid::Uuid;

use crate::api::dto::user_gap_item::{
    GapItemStatus, UserGapItemCreate, UserGapItemDelete, UserGapItemList, UserGapItemSaved,
    UserGapItemUpdate,
};
use crate::api::extract::{Created, Json, Path, Query, UserParam};
use crate::domain::SkillId;
use crate::error::ApiResult;
use crate::services::ServiceError;
use crate::state::AppState;

/// `GET /api/v1/users/{user_id}/gap-items`: the current goal's gap, or the empty view.
pub async fn list_user_gap_items(
    State(state): State<AppState>,
    UserParam(user): UserParam,
) -> ApiResult<Json<UserGapItemList>> {
    Ok(Json(state.user_gap_item.list(user).await?.into()))
}

/// `POST /api/v1/users/{user_id}/gap-items`: adds a graph or custom skill, its missing parents
/// first; on a built path saves the next version (201).
pub async fn create_user_gap_item(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Json(body): Json<UserGapItemCreate>,
) -> ApiResult<Created<UserGapItemSaved>> {
    let (skill, message) = state
        .user_gap_item
        .create(
            user,
            &body.add().map_err(ServiceError::Invalid)?,
            body.expected_version,
        )
        .await?;
    Ok(Created {
        location: format!("/api/v1/users/{}/gap-items/{}", user.0, skill.0),
        body: UserGapItemSaved { message },
    })
}

/// `PATCH /api/v1/users/{user_id}/gap-items/{item_id}`: a review decision.
pub async fn update_user_gap_item(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, item)): Path<(Uuid, Uuid)>,
    Json(body): Json<UserGapItemUpdate>,
) -> ApiResult<Json<UserGapItemSaved>> {
    let approve = body.status == GapItemStatus::Approved;
    let message = state
        .user_gap_item
        .update(user, SkillId(item), approve, body.expected_version);
    Ok(Json(UserGapItemSaved {
        message: message.await?,
    }))
}

/// `DELETE /api/v1/users/{user_id}/gap-items/{item_id}`: removes a skill; finished steps stay.
pub async fn delete_user_gap_item(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, item)): Path<(Uuid, Uuid)>,
    Query(query): Query<UserGapItemDelete>,
) -> ApiResult<Json<UserGapItemSaved>> {
    let seen = query.expected_version;
    let message = state
        .user_gap_item
        .delete(user, SkillId(item), seen)
        .await?;
    Ok(Json(UserGapItemSaved { message }))
}
