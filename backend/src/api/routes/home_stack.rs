//! Routes for `/api/v1/home-stacks` (ROUTES.md 3–4).

use axum::{Router, routing::get};

use crate::api::handlers::home_stack;
use crate::state::AppState;

/// The home stack routes, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/home-stacks", get(home_stack::list_home_stacks))
        .route(
            "/v1/home-stacks/{stack_id}",
            get(home_stack::get_home_stack),
        )
}
