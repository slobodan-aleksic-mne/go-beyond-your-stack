//! Handlers for `/api/v1/users` (routes 13–15).

use axum::extract::State;

use crate::api::dto::user::{User, UserCreate, UserUpdate};
use crate::api::extract::{Browser, Created, Json, UserParam, WithCookie};
use crate::error::ApiResult;
use crate::state::AppState;

/// `POST /api/v1/users`: the onboarding draft becomes a profile (201), and the browser is signed
/// in as it.
pub async fn create_user(
    State(state): State<AppState>,
    browser: Browser,
    Json(body): Json<UserCreate>,
) -> ApiResult<WithCookie<Created<User>>> {
    let token = state.session.key(browser.token.clone()).await?;
    let profile = state.user.create(body.into(), &token).await?;
    let created = Created {
        location: format!("/api/v1/users/{}", profile.user.id.0),
        body: profile.into(),
    };
    Ok(browser.keep(token, created))
}

/// `GET /api/v1/users/{user_id}`: the profile header.
pub async fn get_user(
    State(state): State<AppState>,
    UserParam(user): UserParam,
) -> ApiResult<Json<User>> {
    Ok(Json(state.user.get(user).await?.into()))
}

/// `PATCH /api/v1/users/{user_id}`: a rename or a new home stack.
pub async fn update_user(
    State(state): State<AppState>,
    UserParam(user): UserParam,
    Json(body): Json<UserUpdate>,
) -> ApiResult<Json<User>> {
    Ok(Json(state.user.update(user, body.into()).await?.into()))
}
