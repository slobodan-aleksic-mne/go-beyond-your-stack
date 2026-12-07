//! Handlers for `/api/v1/users/{user_id}/settings` (routes 19–20).

use axum::extract::State;

use crate::api::dto::user_setting::{UserSetting, UserSettingList, UserSettingUpdate};
use crate::api::extract::{Json, Path, UserParam};
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET /api/v1/users/{user_id}/settings`: every setting with its choices.
pub async fn list_user_settings(
    State(state): State<AppState>,
    UserParam(user): UserParam,
) -> ApiResult<Json<UserSettingList>> {
    Ok(Json(state.user_setting.list(user).await?.into()))
}

/// `PATCH /api/v1/users/{user_id}/settings/{setting_id}`: one new value.
pub async fn update_user_setting(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, setting)): Path<(String, String)>,
    Json(body): Json<UserSettingUpdate>,
) -> ApiResult<Json<UserSetting>> {
    let (id, settings) = state
        .user_setting
        .update(user, &setting, body.value.into())
        .await?;
    Ok(Json(UserSetting::of(id, &settings)))
}
