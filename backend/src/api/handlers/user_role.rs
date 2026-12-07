//! Handlers for `/api/v1/users/{user_id}/roles` (routes 27–30).

use axum::extract::State;
use axum::http::StatusCode;
use uuid::Uuid;

use crate::api::dto::user_role::{
    UserRole, UserRoleCreate, UserRoleList, UserRoleSaved, UserRoleUpdate,
};
use crate::api::extract::{Created, Json, Path, UserParam};
use crate::domain::UserRoleId;
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET /api/v1/users/{user_id}/roles`: roles newest first, each with its projects.
pub async fn list_user_roles(
    State(state): State<AppState>,
    UserParam(user): UserParam,
) -> ApiResult<Json<UserRoleList>> {
    let roles = state.user_role.list(user).await?;
    Ok(Json(UserRoleList {
        items: roles.into_iter().map(UserRole::from).collect(),
        import_note: None,
    }))
}

/// `POST /api/v1/users/{user_id}/roles`: a role with its skills and projects (201).
pub async fn create_user_role(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Json(body): Json<UserRoleCreate>,
) -> ApiResult<Created<UserRoleSaved>> {
    let (role, message) = state.user_role.create(user, body.into()).await?;
    Ok(Created {
        location: format!("/api/v1/users/{}/roles/{}", user.0, role.0),
        body: UserRoleSaved { message },
    })
}

/// `PUT /api/v1/users/{user_id}/roles/{role_id}`: fields, skills and projects.
pub async fn update_user_role(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, role)): Path<(Uuid, Uuid)>,
    Json(body): Json<UserRoleUpdate>,
) -> ApiResult<Json<UserRoleSaved>> {
    let saved = state
        .user_role
        .update(user, UserRoleId(role), body.role.into());
    Ok(Json(UserRoleSaved {
        message: saved.await?,
    }))
}

/// `DELETE /api/v1/users/{user_id}/roles/{role_id}`: its projects become side projects (204).
pub async fn delete_user_role(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, role)): Path<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    state.user_role.delete(user, UserRoleId(role)).await?;
    Ok(StatusCode::NO_CONTENT)
}
