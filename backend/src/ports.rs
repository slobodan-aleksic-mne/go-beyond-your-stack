//! Contracts the services need. Traits and their error types only; no adapters.

pub mod clock;
pub mod llm;
pub mod repositories;

pub use clock::Clock;
pub use llm::{LlmClient, LlmError, LlmRequest, LlmTask};

pub use repositories::{
    ContentKey, JobTitleRepository, PlanStart, RepoError, Save, SessionRepository,
    SkillCompletionRepository, SkillContentRepository, SkillExplanationRepository,
    SkillQuizRepository, SkillRepository, StoredQuiz, UserCustomSkillDraftRepository,
    UserGapItemRepository, UserGoalRepository, UserPathRepository, UserProjectRepository,
    UserRepository, UserRoleRepository, UserSettingRepository, UserSkillRepository,
};
