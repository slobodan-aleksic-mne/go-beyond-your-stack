//! Routes for `/api/v1/users/{user_id}/projects` (ROUTES.md 31–34).

use axum::{
    Router,
    routing::{get, put},
};

use crate::api::handlers::user_project;
use crate::state::AppState;

/// The project routes, mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/users/{user_id}/projects",
            get(user_project::list_user_projects).post(user_project::create_user_project),
        )
        .route(
            "/v1/users/{user_id}/projects/{project_id}",
            put(user_project::update_user_project).delete(user_project::delete_user_project),
        )
}
