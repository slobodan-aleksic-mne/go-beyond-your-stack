//! Contracts the services need. Traits and their error types only; no adapters.

pub mod clock;
pub mod repositories;

pub use clock::Clock;

pub use repositories::{
    GapEdit, JobTitleRepository, RepoError, SessionRepository, SkillCompletionRepository,
    SkillRepository, UserGapItemRepository, UserGoalRepository, UserPathRepository,
    UserProjectRepository, UserRepository, UserRoleRepository, UserSettingRepository,
    UserSkillRepository,
};
