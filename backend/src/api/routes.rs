//! The whole API as one table, in ROUTES.md order: this file holds the general routes,
//! `user.rs` everything under one user. Every path is written in full, with Axum 0.8 `{param}` syntax.

mod user;

use axum::{
    Router,
    routing::{get, post},
};

use crate::api::handlers::{
    goal_role, goal_stack, health, home_stack, job_title, onboarding_check, onboarding_option,
    session, skill, stack_suggestion, user as users,
};
use crate::error::ApiError;
use crate::state::AppState;

/// Every route, mounted once under `/api`. A path no route serves answers with a JSON 404.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health::get_health))
        .route("/v1/skills", get(skill::search_skills))
        .route("/v1/home-stacks", get(home_stack::list_home_stacks))
        .route(
            "/v1/home-stacks/{stack_id}",
            get(home_stack::get_home_stack),
        )
        .route("/v1/goal-stacks", get(goal_stack::list_goal_stacks))
        .route("/v1/goal-roles", get(goal_role::list_goal_roles))
        .route("/v1/job-titles", get(job_title::list_job_titles))
        .route(
            "/v1/stack-suggestions",
            post(stack_suggestion::create_stack_suggestion),
        )
        .route(
            "/v1/onboarding-options",
            get(onboarding_option::list_onboarding_options),
        )
        .route(
            "/v1/onboarding-checks",
            post(onboarding_check::create_onboarding_check),
        )
        .route("/v1/users", post(users::create_user))
        .route(
            "/v1/users/{user_id}",
            get(users::get_user).patch(users::update_user),
        )
        .route("/v1/sessions", post(session::create_session))
        .route(
            "/v1/sessions/{session_id}",
            get(session::get_session).delete(session::delete_session),
        )
        .merge(user::router())
        .fallback(|| async { ApiError::route_not_found() })
}
