//! Handlers for `/api/v1/sessions` (routes 16–18). The one session's id is `current`.

use axum::{extract::State, http::StatusCode};

use crate::api::dto::session::{Session, SessionCreate};
use crate::api::extract::{Created, Json, Path};
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;

/// `POST /api/v1/sessions`: sign in as a saved profile or as the demo user (201).
pub async fn create_session(
    State(state): State<AppState>,
    Json(body): Json<SessionCreate>,
) -> ApiResult<Created<Session>> {
    // `{ demo: false }` asks for nothing: a malformed request, like a missing field.
    if matches!(body, SessionCreate::Demo { demo: false }) {
        return Err(ApiError::from_status(StatusCode::BAD_REQUEST));
    }
    Ok(Created {
        location: "/api/v1/sessions/current".into(),
        body: state.session.create(body.into()).await?.into(),
    })
}

/// `GET /api/v1/sessions/{session_id}`: who is signed in.
pub async fn get_session(
    State(state): State<AppState>,
    Path(session): Path<String>,
) -> ApiResult<Json<Session>> {
    Ok(Json(state.session.get(&session).await?.into()))
}

/// `DELETE /api/v1/sessions/{session_id}`: sign out; the profile stays (204).
pub async fn delete_session(
    State(state): State<AppState>,
    Path(session): Path<String>,
) -> ApiResult<StatusCode> {
    state.session.delete(&session).await?;
    Ok(StatusCode::NO_CONTENT)
}
