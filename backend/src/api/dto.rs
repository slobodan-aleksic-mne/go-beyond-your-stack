//! Request and response shapes, one file per route file (DTOS.md). ts-rs exports each one to
//! `frontend/src/api/generated/`.

pub mod error;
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
mod years;
