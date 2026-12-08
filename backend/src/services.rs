//! Use cases as structs, one file per entity (backend/CLAUDE.md "Naming across layers"),
//! and the one error type they all return.

pub mod experience;
pub mod goal_role;
pub mod goal_stack;
pub mod health;
pub mod home_stack;
pub mod job_title;
pub mod journey;
pub mod learned;
pub mod onboarding_check;
pub mod onboarding_option;
pub mod path_badge;
pub mod path_progress_report;
pub mod project_skill;
pub mod prompts;
pub mod quiz_attempt;
pub mod session;
pub mod skill;
pub mod skill_checklist_item;
pub mod skill_completion;
pub mod skill_content;
pub mod skill_explanation;
pub mod skill_quiz;
pub mod stack_suggestion;
pub mod step_ask;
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

pub use goal_role::GoalRoleService;
pub use goal_stack::GoalStackService;
pub use health::HealthService;
pub use home_stack::HomeStackService;
pub use job_title::JobTitleService;
pub use learned::LearnedService;
pub use onboarding_check::OnboardingCheckService;
pub use onboarding_option::OnboardingOptionService;
pub use path_badge::PathBadgeService;
pub use path_progress_report::PathProgressReportService;
pub use project_skill::ProjectSkillService;
pub use quiz_attempt::QuizAttemptService;
pub use session::{DemoJourney, SessionService};
pub use skill::SkillService;
pub use skill_checklist_item::SkillChecklistItemService;
pub use skill_completion::SkillCompletionService;
pub use skill_content::SkillContentService;
pub use skill_explanation::SkillExplanationService;
pub use skill_quiz::SkillQuizService;
pub use stack_suggestion::StackSuggestionService;
pub use user::UserService;
pub use user_custom_skill_draft::UserCustomSkillDraftService;
pub use user_gap_item::UserGapItemService;
pub use user_gap_preview::UserGapPreviewService;
pub use user_goal::UserGoalService;
pub use user_goal_option::UserGoalOptionService;
pub use user_goal_preview::UserGoalPreviewService;
pub use user_path::UserPathService;
pub use user_project::UserProjectService;
pub use user_role::UserRoleService;
pub use user_schedule_restart::UserScheduleRestartService;
pub use user_setting::UserSettingService;
pub use user_skill::UserSkillService;
pub use user_skill_option::UserSkillOptionService;

use crate::domain::FieldErrors;
use crate::ports::RepoError;

/// What a use case can report; `error.rs` turns it into an HTTP status and an `ErrorBody`.
#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    /// 404: unknown id, or another user's.
    #[error("{0} not found")]
    NotFound(&'static str),
    /// 422: one message per invalid field.
    #[error("Check the highlighted fields.")]
    Invalid(FieldErrors),
    /// 409: a concurrent change, or a rule a state forbids (removing a finished skill).
    #[error("{0}")]
    Conflict(String),
    /// 401: this browser is not signed in.
    #[error("Sign in first.")]
    SignedOut,
    /// 503: an AI-only action while AI assistance is off or failing.
    #[error("{0}")]
    AiUnavailable(String),
    /// 500: anything unexpected; logged, never shown.
    #[error("internal error: {0}")]
    Internal(#[source] Box<dyn std::error::Error + Send + Sync>),
}

impl From<RepoError> for ServiceError {
    fn from(error: RepoError) -> Self {
        match error {
            RepoError::NotFound(entity) => Self::NotFound(entity),
            RepoError::Conflict(reason) => Self::Conflict(reason),
            other => Self::Internal(Box::new(other)),
        }
    }
}

impl From<FieldErrors> for ServiceError {
    fn from(errors: FieldErrors) -> Self {
        Self::Invalid(errors)
    }
}

/// What every service method returns.
pub type ServiceResult<T> = Result<T, ServiceError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repository_errors_keep_their_meaning() {
        assert!(matches!(
            ServiceError::from(RepoError::NotFound("goal")),
            ServiceError::NotFound("goal")
        ));
        assert!(matches!(
            ServiceError::from(RepoError::Conflict("stale".into())),
            ServiceError::Conflict(_)
        ));
        assert!(matches!(
            ServiceError::from(RepoError::Corrupt("kind".into())),
            ServiceError::Internal(_)
        ));
    }
}
