//! Handlers for `/api/v1/users/{user_id}/projects` (routes 31–34).

use axum::extract::State;
use axum::http::StatusCode;
use uuid::Uuid;

use crate::api::dto::user_project::{
    LearnedStack, UserProject, UserProjectCreate, UserProjectList, UserProjectSaved,
    UserProjectUpdate,
};
use crate::api::extract::{Created, Json, Path, UserParam};
use crate::domain::UserProjectId;
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET /api/v1/users/{user_id}/projects`: projects oldest first, and the stacks learned.
pub async fn list_user_projects(
    State(state): State<AppState>,
    UserParam(user): UserParam,
) -> ApiResult<Json<UserProjectList>> {
    let projects = state.user_project.list(user).await?;
    let stacks = state.user_project.stacks(user).await?;
    Ok(Json(UserProjectList {
        items: projects.into_iter().map(UserProject::from).collect(),
        stacks: stacks.into_iter().map(LearnedStack::from).collect(),
    }))
}

/// `POST /api/v1/users/{user_id}/projects`: in a role or on the side (201).
pub async fn create_user_project(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Json(body): Json<UserProjectCreate>,
) -> ApiResult<Created<UserProjectSaved>> {
    let (project, message) = state.user_project.create(user, body.into()).await?;
    Ok(Created {
        location: format!("/api/v1/users/{}/projects/{}", user.0, project.0),
        body: UserProjectSaved { message },
    })
}

/// `PUT /api/v1/users/{user_id}/projects/{project_id}`: fields, role and skills.
pub async fn update_user_project(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, project)): Path<(Uuid, Uuid)>,
    Json(body): Json<UserProjectUpdate>,
) -> ApiResult<Json<UserProjectSaved>> {
    let id = UserProjectId(project);
    let saved = state.user_project.update(user, id, body.project.into());
    Ok(Json(UserProjectSaved {
        message: saved.await?,
    }))
}

/// `DELETE /api/v1/users/{user_id}/projects/{project_id}` (204).
pub async fn delete_user_project(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, project)): Path<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    state
        .user_project
        .delete(user, UserProjectId(project))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
