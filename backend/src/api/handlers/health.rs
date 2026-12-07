//! Handlers for `/api/health` (ROUTES.md route 1).

use axum::extract::State;

use crate::api::dto::health::Health;
use crate::api::extract::Json;
use crate::state::AppState;

/// `GET /api/health`: never fails, never touches the database.
pub async fn get_health(State(state): State<AppState>) -> Json<Health> {
    Json(state.health.get().into())
}
