//! Handlers for `/api/v1/sessions` (routes 16–18). A browser's own session is `current`.

use axum::{extract::State, http::StatusCode};

use crate::api::dto::session::{Session, SessionCreate};
use crate::api::extract::{Browser, Created, Json, Path, WithCookie};
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;

/// `POST /api/v1/sessions`: sign in as one of this browser's profiles or as the demo
/// user (201).
pub async fn create_session(
    State(state): State<AppState>,
    browser: Browser,
    Json(body): Json<SessionCreate>,
) -> ApiResult<WithCookie<Created<Session>>> {
    // `{ demo: false }` asks for nothing: a malformed request, like a missing field.
    if matches!(body, SessionCreate::Demo { demo: false }) {
        return Err(ApiError::from_status(StatusCode::BAD_REQUEST));
    }
    let session = &state.session;
    let (token, view) = session.create(body.into(), browser.token.clone()).await?;
    let created = Created {
        location: "/api/v1/sessions/current".into(),
        body: view.into(),
    };
    Ok(browser.keep(token, created))
}

/// `GET /api/v1/sessions/{session_id}`: who is signed in.
pub async fn get_session(
    State(state): State<AppState>,
    browser: Browser,
    Path(session): Path<String>,
) -> ApiResult<Json<Session>> {
    Ok(Json(
        (state.session)
            .get(&session, browser.token.as_ref())
            .await?
            .into(),
    ))
}

/// `DELETE /api/v1/sessions/{session_id}`: sign out; the profile stays (204).
pub async fn delete_session(
    State(state): State<AppState>,
    browser: Browser,
    Path(session): Path<String>,
) -> ApiResult<StatusCode> {
    let token = browser.token.as_ref();
    state.session.delete(&session, token).await?;
    Ok(StatusCode::NO_CONTENT)
}
