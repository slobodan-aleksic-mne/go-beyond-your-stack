//! Routes for `/api/v1/users/{user_id}/gap-items` (ROUTES.md 40–43).

use axum::{
    Router,
    routing::{get, patch},
};

use crate::api::handlers::user_gap_item;
use crate::state::AppState;

/// The gap routes, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/users/{user_id}/gap-items",
            get(user_gap_item::list_user_gap_items).post(user_gap_item::create_user_gap_item),
        )
        .route(
            "/v1/users/{user_id}/gap-items/{item_id}",
            patch(user_gap_item::update_user_gap_item).delete(user_gap_item::delete_user_gap_item),
        )
}
