//! Repository ports, one file per stored entity (backend/CLAUDE.md "Naming across layers"),
//! and the one error type they all return.

pub mod job_title;
pub mod session;
pub mod skill;
pub mod skill_completion;
pub mod skill_content;
pub mod skill_explanation;
pub mod skill_quiz;
pub mod user;
pub mod user_custom_skill_draft;
pub mod user_gap_item;
pub mod user_goal;
pub mod user_path;
pub mod user_project;
pub mod user_role;
pub mod user_setting;
pub mod user_skill;

pub use job_title::JobTitleRepository;
pub use session::SessionRepository;
pub use skill::SkillRepository;
pub use skill_completion::SkillCompletionRepository;
pub use skill_content::{ContentKey, SkillContentRepository};
pub use skill_explanation::SkillExplanationRepository;
pub use skill_quiz::{SkillQuizRepository, StoredQuiz};
pub use user::UserRepository;
pub use user_custom_skill_draft::UserCustomSkillDraftRepository;
pub use user_gap_item::UserGapItemRepository;
pub use user_goal::UserGoalRepository;
pub use user_path::UserPathRepository;
pub use user_project::UserProjectRepository;
pub use user_role::UserRoleRepository;
pub use user_setting::{PlanStart, UserSettingRepository};
pub use user_skill::UserSkillRepository;

/// Whether a save adds a row or rewrites a stored one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Save {
    /// The row is new.
    New,
    /// The row must exist already (`NotFound` otherwise).
    Existing,
}

/// What a repository can report. Adapters map their driver errors into it; services map it on.
#[derive(Debug, thiserror::Error)]
pub enum RepoError {
    /// The row is missing, or it belongs to another user (reported the same way: 404).
    #[error("{0} not found")]
    NotFound(&'static str),
    /// A concurrent write won: a stale version, a lock timeout or a unique violation (409).
    #[error("conflict: {0}")]
    Conflict(String),
    /// Stored data the domain cannot read (an unknown enum text, an out-of-range number).
    #[error("stored data is invalid: {0}")]
    Corrupt(String),
    /// The database failed. Details go to the logs only.
    #[error("storage failure: {0}")]
    Storage(#[source] Box<dyn std::error::Error + Send + Sync>),
}
