//! The one API test binary: every route through the real router, one module per route file,
//! named like that file in every layer (backend/CLAUDE.md "Naming across layers").

mod support;

mod api {
    mod health;
    mod session;
    mod user;
    mod user_setting;
}
