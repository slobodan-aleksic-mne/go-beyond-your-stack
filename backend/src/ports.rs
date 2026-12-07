//! Contracts the services need. Traits and their error types only; no adapters.

pub mod repositories;

pub use repositories::{
    RepoError, SessionRepository, SkillRepository, UserRepository, UserSettingRepository,
    UserSkillRepository,
};
