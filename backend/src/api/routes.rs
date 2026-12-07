//! Every resource router, merged in ROUTES.md order. Axum 0.8 `{param}` syntax.

pub mod health;
pub mod session;
pub mod user;
pub mod user_setting;

use axum::Router;

use crate::error::ApiError;
use crate::state::AppState;

/// The whole API, mounted once under `/api`. A path no route serves answers with a JSON 404.
pub fn router() -> Router<AppState> {
    Router::new()
        .merge(health::router())
        .merge(user::router())
        .merge(session::router())
        .merge(user_setting::router())
        .fallback(|| async { ApiError::route_not_found() })
}
