//! Handlers for `/api/v1/users/{user_id}/skills/{skill_id}/checklist-items` (routes 56–57).

use axum::extract::State;
use uuid::Uuid;

use crate::api::dto::skill_checklist_item::{
    SkillChecklistItem, SkillChecklistItemList, SkillChecklistItemUpdate,
};
use crate::api::extract::{Json, Path, UserParam};
use crate::domain::SkillId;
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET …/skills/{skill_id}/checklist-items`: ticked items and whether "Mark as done" unlocks.
pub async fn list_skill_checklist_items(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, skill)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<SkillChecklistItemList>> {
    let list = state
        .skill_checklist_item
        .list(user, SkillId(skill))
        .await?;
    Ok(Json(list.into()))
}

/// `PUT …/skills/{skill_id}/checklist-items/{item_id}` `{ isDone }`: ticks or unticks an item.
pub async fn update_skill_checklist_item(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, skill, item)): Path<(Uuid, Uuid, u8)>,
    Json(body): Json<SkillChecklistItemUpdate>,
) -> ApiResult<Json<SkillChecklistItem>> {
    let service = &state.skill_checklist_item;
    service
        .update(user, SkillId(skill), item, body.is_done)
        .await?;
    Ok(Json(SkillChecklistItem {
        id: item.to_string(),
        is_done: body.is_done,
    }))
}
