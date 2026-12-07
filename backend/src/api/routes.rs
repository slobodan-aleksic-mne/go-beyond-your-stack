//! Every resource router, merged in ROUTES.md order. Axum 0.8 `{param}` syntax.

pub mod goal_role;
pub mod goal_stack;
pub mod health;
pub mod home_stack;
pub mod job_title;
pub mod onboarding_check;
pub mod onboarding_option;
pub mod path_badge;
pub mod path_progress_report;
pub mod quiz_attempt;
pub mod session;
pub mod skill;
pub mod skill_checklist_item;
pub mod skill_completion;
pub mod skill_content;
pub mod skill_explanation;
pub mod skill_quiz;
pub mod stack_suggestion;
pub mod user;
pub mod user_custom_skill_draft;
pub mod user_gap_item;
pub mod user_gap_preview;
pub mod user_goal;
pub mod user_goal_option;
pub mod user_goal_preview;
pub mod user_path;
pub mod user_project;
pub mod user_role;
pub mod user_schedule_restart;
pub mod user_setting;
pub mod user_skill;
pub mod user_skill_option;

use axum::Router;

use crate::error::ApiError;
use crate::state::AppState;

/// The whole API, mounted once under `/api`. A path no route serves answers with a JSON 404.
pub fn router() -> Router<AppState> {
    Router::new()
        .merge(health::router())
        .merge(skill::router())
        .merge(home_stack::router())
        .merge(goal_stack::router())
        .merge(goal_role::router())
        .merge(job_title::router())
        .merge(onboarding_option::router())
        .merge(onboarding_check::router())
        .merge(user::router())
        .merge(session::router())
        .merge(user_custom_skill_draft::router())
        .merge(user_gap_item::router())
        .merge(user_gap_preview::router())
        .merge(user_goal::router())
        .merge(user_goal_preview::router())
        .merge(user_path::router())
        .merge(path_badge::router())
        .merge(path_progress_report::router())
        .merge(skill_checklist_item::router())
        .merge(skill_completion::router())
        .merge(skill_content::router())
        .merge(skill_explanation::router())
        .merge(skill_quiz::router())
        .merge(stack_suggestion::router())
        .merge(quiz_attempt::router())
        .merge(user_schedule_restart::router())
        .merge(user_goal_option::router())
        .merge(user_setting::router())
        .merge(user_skill::router())
        .merge(user_skill_option::router())
        .merge(user_role::router())
        .merge(user_project::router())
        .fallback(|| async { ApiError::route_not_found() })
}
