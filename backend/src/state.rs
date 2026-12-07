//! The composition root: the only module that chooses adapters and builds services.

use std::sync::Arc;

use crate::services::{
    GoalRoleService, GoalStackService, HealthService, HomeStackService, JobTitleService,
    OnboardingCheckService, OnboardingOptionService, PathBadgeService, PathProgressReportService,
    QuizAttemptService, SessionService, SkillChecklistItemService, SkillCompletionService,
    SkillContentService, SkillExplanationService, SkillQuizService, SkillService,
    StackSuggestionService, UserCustomSkillDraftService, UserGapItemService, UserGapPreviewService,
    UserGoalOptionService, UserGoalPreviewService, UserGoalService, UserPathService,
    UserProjectService, UserRoleService, UserScheduleRestartService, UserService,
    UserSettingService, UserSkillOptionService, UserSkillService,
};

mod build;
mod llm;
mod repositories;
mod with;

pub use repositories::Repositories;

/// What every handler receives: services only, one field per route file, named like the file
/// (backend/CLAUDE.md "Naming across layers").
#[derive(Debug, Clone)]
pub struct AppState {
    /// `GET /api/health`.
    pub health: Arc<HealthService>,
    /// `/api/v1/skills`.
    pub skill: Arc<SkillService>,
    /// `/api/v1/home-stacks`.
    pub home_stack: Arc<HomeStackService>,
    /// `/api/v1/goal-stacks`.
    pub goal_stack: Arc<GoalStackService>,
    /// `/api/v1/goal-roles`.
    pub goal_role: Arc<GoalRoleService>,
    /// `/api/v1/job-titles`.
    pub job_title: Arc<JobTitleService>,
    /// `/api/v1/onboarding-options`.
    pub onboarding_option: Arc<OnboardingOptionService>,
    /// `/api/v1/onboarding-checks`.
    pub onboarding_check: Arc<OnboardingCheckService>,
    /// `/api/v1/stack-suggestions`.
    pub stack_suggestion: Arc<StackSuggestionService>,
    /// `/api/v1/users`.
    pub user: Arc<UserService>,
    /// `/api/v1/sessions`.
    pub session: Arc<SessionService>,
    /// `/api/v1/users/{user_id}/settings`.
    pub user_setting: Arc<UserSettingService>,
    /// `/api/v1/users/{user_id}/skills`.
    pub user_skill: Arc<UserSkillService>,
    /// `/api/v1/users/{user_id}/skill-options`.
    pub user_skill_option: Arc<UserSkillOptionService>,
    /// `/api/v1/users/{user_id}/roles`.
    pub user_role: Arc<UserRoleService>,
    /// `/api/v1/users/{user_id}/projects`.
    pub user_project: Arc<UserProjectService>,
    /// `/api/v1/users/{user_id}/goals`.
    pub user_goal: Arc<UserGoalService>,
    /// `/api/v1/users/{user_id}/goal-options`.
    pub user_goal_option: Arc<UserGoalOptionService>,
    /// `…/skills/{skill_id}/checklist-items`.
    pub skill_checklist_item: Arc<SkillChecklistItemService>,
    /// `…/skills/{skill_id}/contents`.
    pub skill_content: Arc<SkillContentService>,
    /// `…/skills/{skill_id}/completions`.
    pub skill_completion: Arc<SkillCompletionService>,
    /// `/api/v1/users/{user_id}/goal-previews`.
    pub user_goal_preview: Arc<UserGoalPreviewService>,
    /// `/api/v1/users/{user_id}/gap-items`.
    pub user_gap_item: Arc<UserGapItemService>,
    /// `/api/v1/users/{user_id}/custom-skill-drafts`.
    pub user_custom_skill_draft: Arc<UserCustomSkillDraftService>,
    /// `/api/v1/users/{user_id}/gap-previews`.
    pub user_gap_preview: Arc<UserGapPreviewService>,
    /// `/api/v1/users/{user_id}/paths`.
    pub user_path: Arc<UserPathService>,
    /// `…/skills/{skill_id}/explanations`.
    pub skill_explanation: Arc<SkillExplanationService>,
    /// `…/skills/{skill_id}/quizzes`.
    pub skill_quiz: Arc<SkillQuizService>,
    /// `…/quizzes/{quiz_id}/attempts`.
    pub quiz_attempt: Arc<QuizAttemptService>,
    /// `…/paths/{path_id}/badges`.
    pub path_badge: Arc<PathBadgeService>,
    /// `…/paths/{path_id}/progress-reports`.
    pub path_progress_report: Arc<PathProgressReportService>,
    /// `/api/v1/users/{user_id}/schedule-restarts`.
    pub user_schedule_restart: Arc<UserScheduleRestartService>,
}
