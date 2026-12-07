//! Handlers for `/api/v1/users/{user_id}/skills` (routes 21–24).

use axum::extract::State;
use uuid::Uuid;

use crate::api::dto::user_skill::{
    UserSkillCreate, UserSkillList, UserSkillQuery, UserSkillUpdate,
};
use crate::api::extract::{Created, Json, Path, Query, UserParam};
use crate::domain::{SkillFilter, SkillId, SkillSort};
use crate::error::ApiResult;
use crate::state::AppState;

/// `GET /api/v1/users/{user_id}/skills?filter=&sort=`: the skills panel.
pub async fn list_user_skills(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Query(query): Query<UserSkillQuery>,
) -> ApiResult<Json<UserSkillList>> {
    let filter = SkillFilter::parse(query.filter.as_deref());
    let sort = SkillSort::parse(query.sort.as_deref());
    let view = state.user_skill.list(user, filter, sort).await?;
    Ok(Json(view.into()))
}

/// `POST /api/v1/users/{user_id}/skills`: a skill and the parents it builds on (201).
pub async fn create_user_skill(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Json(body): Json<UserSkillCreate>,
) -> ApiResult<Created<UserSkillList>> {
    let list = state.user_skill.create(user, body.into()).await?;
    Ok(Created {
        location: format!("/api/v1/users/{}/skills", user.0),
        body: list.into(),
    })
}

/// `PATCH /api/v1/users/{user_id}/skills/{skill_id}`: level, and years when sent.
pub async fn update_user_skill(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, skill)): Path<(Uuid, Uuid)>,
    Json(body): Json<UserSkillUpdate>,
) -> ApiResult<Json<UserSkillList>> {
    let list = state
        .user_skill
        .update(user, SkillId(skill), body.level, body.years);
    Ok(Json(list.await?.into()))
}

/// `DELETE /api/v1/users/{user_id}/skills/{skill_id}`: the skill and what builds on it.
pub async fn delete_user_skill(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Path((_, skill)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<UserSkillList>> {
    Ok(Json(
        state.user_skill.delete(user, SkillId(skill)).await?.into(),
    ))
}
