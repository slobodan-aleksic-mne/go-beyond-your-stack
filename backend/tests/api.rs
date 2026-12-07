//! The one API test binary: every route through the real router, one module per route file,
//! named like that file in every layer (backend/CLAUDE.md "Naming across layers").

mod support;

mod api {
    mod health;
    mod job_title;
    mod session;
    mod skill;
    mod user;
    mod user_project;
    mod user_role;
    mod user_setting;
    mod user_skill;
    mod user_skill_option;
}
