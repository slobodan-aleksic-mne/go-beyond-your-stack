//! `UserParam`: the guard of every user route. A handler cannot get a user's id without it.

use axum::{extract::FromRequestParts, http::request::Parts};
use serde::Deserialize;
use uuid::Uuid;

use super::{Browser, Path};
use crate::domain::UserId;
use crate::error::ApiError;
use crate::state::AppState;

/// The `{user_id}` of every `/v1/users/{user_id}/…` route, and its guard: a handler only gets
/// the id when the browser is signed in as that user (401 when signed out, 404 for anyone
/// else's id). Other ids in the same path are ignored here; the handler reads them with `Path`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserParam(pub UserId);

/// The one path parameter `UserParam` reads.
#[derive(Deserialize)]
struct UserIdSegment {
    user_id: Uuid,
}

impl FromRequestParts<AppState> for UserParam {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let Path(UserIdSegment { user_id }) = Path::from_request_parts(parts, state).await?;
        let browser = Browser::of(&parts.headers);
        let user = UserId(user_id);
        state.session.guard(browser.token.as_ref(), user).await?;
        Ok(Self(user))
    }
}
