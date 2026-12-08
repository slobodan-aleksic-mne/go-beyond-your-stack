//! Handlers for `/api/v1/stack-suggestions` (route 8).

use axum::extract::State;

use crate::api::dto::stack_suggestion::{StackSuggestionCreate, StackSuggestions};
use crate::api::extract::{Browser, Json};
use crate::error::ApiResult;
use crate::state::AppState;

/// `POST /api/v1/stack-suggestions`: stacks for a project (the signed-in user's AI
/// switch is honoured); nothing is saved, so the answer is 200 with no `Location`.
pub async fn create_stack_suggestion(
    State(state): State<AppState>,
    browser: Browser,
    Json(body): Json<StackSuggestionCreate>,
) -> ApiResult<Json<StackSuggestions>> {
    let user = state.session.user(browser.token.as_ref()).await?;
    let home = body.home_stack.as_deref().unwrap_or_default();
    let suggestion = &state.stack_suggestion;
    let view = suggestion.create(&body.description, home, user).await?;
    Ok(Json(view.into()))
}
