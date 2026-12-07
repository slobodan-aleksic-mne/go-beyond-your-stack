//! Request and response shapes, one file per route file (DTOS.md). ts-rs exports each one to
//! `frontend/src/api/generated/`.

pub mod error;
pub mod health;
pub mod session;
pub mod skill;
pub mod user;
pub mod user_setting;
pub mod user_skill;
pub mod user_skill_option;
