//! The routes of one user, `/api/v1/users/{user_id}/…`. Their handlers take `UserParam`, the guard
//! that lets a request pass only when the browser is signed in as that user.

use axum::{
    Router,
    routing::{get, patch, post, put},
};

use crate::api::handlers::{
    path_badge, path_progress_report, quiz_attempt, skill_checklist_item, skill_completion,
    skill_content, skill_explanation, skill_quiz, user, user_custom_skill_draft, user_gap_item,
    user_gap_preview, user_goal, user_goal_option, user_goal_preview, user_path, user_project,
    user_role, user_schedule_restart, user_setting, user_skill, user_skill_option,
};
use crate::state::AppState;

/// A user's routes, in ROUTES.md order.
pub fn router() -> Router<AppState> {
    profile().merge(goal_and_path()).merge(steps())
}

/// Who the user is: settings, skills, jobs and projects.
fn profile() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/users/{user_id}",
            get(user::get_user).patch(user::update_user),
        )
        .route(
            "/v1/users/{user_id}/settings",
            get(user_setting::list_user_settings),
        )
        .route(
            "/v1/users/{user_id}/settings/{setting_id}",
            patch(user_setting::update_user_setting),
        )
        .route(
            "/v1/users/{user_id}/skills",
            get(user_skill::list_user_skills).post(user_skill::create_user_skill),
        )
        .route(
            "/v1/users/{user_id}/skills/{skill_id}",
            patch(user_skill::update_user_skill).delete(user_skill::delete_user_skill),
        )
        .route(
            "/v1/users/{user_id}/skill-options",
            get(user_skill_option::list_user_skill_options),
        )
        .route(
            "/v1/users/{user_id}/custom-skill-drafts",
            post(user_custom_skill_draft::create_user_custom_skill_draft),
        )
        .route(
            "/v1/users/{user_id}/roles",
            get(user_role::list_user_roles).post(user_role::create_user_role),
        )
        .route(
            "/v1/users/{user_id}/roles/{role_id}",
            put(user_role::update_user_role).delete(user_role::delete_user_role),
        )
        .route(
            "/v1/users/{user_id}/projects",
            get(user_project::list_user_projects).post(user_project::create_user_project),
        )
        .route(
            "/v1/users/{user_id}/projects/{project_id}",
            put(user_project::update_user_project).delete(user_project::delete_user_project),
        )
}

/// The goal, its gap and the path built from it.
fn goal_and_path() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/users/{user_id}/goals",
            get(user_goal::list_user_goals).post(user_goal::create_user_goal),
        )
        .route(
            "/v1/users/{user_id}/goal-options",
            get(user_goal_option::list_user_goal_options),
        )
        .route(
            "/v1/users/{user_id}/goal-previews",
            post(user_goal_preview::create_user_goal_preview),
        )
        .route(
            "/v1/users/{user_id}/gap-items",
            get(user_gap_item::list_user_gap_items).post(user_gap_item::create_user_gap_item),
        )
        .route(
            "/v1/users/{user_id}/gap-items/{item_id}",
            patch(user_gap_item::update_user_gap_item).delete(user_gap_item::delete_user_gap_item),
        )
        .route(
            "/v1/users/{user_id}/gap-previews",
            post(user_gap_preview::create_user_gap_preview),
        )
        .route(
            "/v1/users/{user_id}/paths",
            get(user_path::list_user_paths).post(user_path::create_user_path),
        )
        .route(
            "/v1/users/{user_id}/paths/{path_id}",
            get(user_path::get_user_path).patch(user_path::update_user_path),
        )
        .route(
            "/v1/users/{user_id}/paths/{path_id}/badges",
            get(path_badge::list_path_badges),
        )
        .route(
            "/v1/users/{user_id}/paths/{path_id}/progress-reports",
            get(path_progress_report::list_path_progress_reports),
        )
}

/// Learning a step: notes, quiz, checklist and completion; and the study plan.
fn steps() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/users/{user_id}/skills/{skill_id}/contents",
            get(skill_content::list_skill_contents),
        )
        .route(
            "/v1/users/{user_id}/skills/{skill_id}/explanations",
            post(skill_explanation::create_skill_explanation),
        )
        .route(
            "/v1/users/{user_id}/skills/{skill_id}/quizzes",
            get(skill_quiz::list_skill_quizzes),
        )
        .route(
            "/v1/users/{user_id}/skills/{skill_id}/quizzes/{quiz_id}",
            get(skill_quiz::get_skill_quiz),
        )
        .route(
            "/v1/users/{user_id}/skills/{skill_id}/quizzes/{quiz_id}/attempts",
            post(quiz_attempt::create_quiz_attempt),
        )
        .route(
            "/v1/users/{user_id}/skills/{skill_id}/checklist-items",
            get(skill_checklist_item::list_skill_checklist_items),
        )
        .route(
            "/v1/users/{user_id}/skills/{skill_id}/checklist-items/{item_id}",
            put(skill_checklist_item::update_skill_checklist_item),
        )
        .route(
            "/v1/users/{user_id}/skills/{skill_id}/completions",
            post(skill_completion::create_skill_completion),
        )
        .route(
            "/v1/users/{user_id}/schedule-restarts",
            post(user_schedule_restart::create_user_schedule_restart),
        )
}
