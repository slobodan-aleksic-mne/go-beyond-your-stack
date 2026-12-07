//! Routes for `…/skills/{skill_id}/checklist-items` (ROUTES.md 56–57).

use axum::{
    Router,
    routing::{get, put},
};

use crate::api::handlers::skill_checklist_item;
use crate::state::AppState;

/// The checklist routes, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/users/{user_id}/skills/{skill_id}/checklist-items",
            get(skill_checklist_item::list_skill_checklist_items),
        )
        .route(
            "/v1/users/{user_id}/skills/{skill_id}/checklist-items/{item_id}",
            put(skill_checklist_item::update_skill_checklist_item),
        )
}
