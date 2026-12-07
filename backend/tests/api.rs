//! The one API test binary: every route through the real router, one module per route file,
//! named like that file in every layer (backend/CLAUDE.md "Naming across layers").

mod support;

mod api {
    mod goal_role;
    mod goal_stack;
    mod health;
    mod home_stack;
    mod job_title;
    mod onboarding_check;
    mod onboarding_option;
    mod path_badge;
    mod path_progress_report;
    mod quiz_attempt;
    mod session;
    mod skill;
    mod skill_checklist_item;
    mod skill_completion;
    mod skill_content;
    mod skill_explanation;
    mod skill_quiz;
    mod stack_suggestion;
    mod user;
    mod user_custom_skill_draft;
    mod user_gap_item;
    mod user_gap_preview;
    mod user_goal;
    mod user_goal_option;
    mod user_goal_preview;
    mod user_path;
    mod user_project;
    mod user_role;
    mod user_schedule_restart;
    mod user_setting;
    mod user_skill;
    mod user_skill_option;
}
