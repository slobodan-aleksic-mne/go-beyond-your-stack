//! Handlers for `/api/v1/stack-suggestions` (route 8).

use axum::extract::State;

use crate::api::dto::stack_suggestion::{StackSuggestionCreate, StackSuggestions};
use crate::api::extract::Json;
use crate::error::ApiResult;
use crate::services::ServiceError;
use crate::state::AppState;

/// `POST /api/v1/stack-suggestions`: stacks for a project (the user's AI switch honoured when
/// `userId` is sent); nothing is saved, so the answer is 200 with no `Location`.
pub async fn create_stack_suggestion(
    State(state): State<AppState>,
    Json(body): Json<StackSuggestionCreate>,
) -> ApiResult<Json<StackSuggestions>> {
    let user = body.user().map_err(ServiceError::Invalid)?;
    let home = body.home_stack.as_deref().unwrap_or_default();
    let suggestion = &state.stack_suggestion;
    let view = suggestion.create(&body.description, home, user).await?;
    Ok(Json(view.into()))
}
