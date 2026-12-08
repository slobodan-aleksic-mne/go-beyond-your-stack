//! `AppState::with`: every service built on the given adapters.

use std::sync::Arc;

use crate::config::{Config, LlmProvider};
use crate::services::{
    DemoJourney, GoalRoleService, GoalStackService, HealthService, HomeStackService,
    JobTitleService, LearnedService, OnboardingCheckService, OnboardingOptionService,
    PathBadgeService, PathProgressReportService, QuizAttemptService, SessionService,
    SkillChecklistItemService, SkillCompletionService, SkillService, StackSuggestionService,
    UserGapItemService, UserGapPreviewService, UserGoalOptionService, UserGoalPreviewService,
    UserGoalService, UserPathService, UserScheduleRestartService, UserSettingService,
    UserSkillOptionService, UserSkillService,
};
use crate::state::{AppState, Repositories};

impl AppState {
    /// Builds every service on the given repositories (tests pass in-memory ones).
    #[must_use]
    pub fn with(config: &Config, r: Repositories) -> Self {
        let is_ai_configured = config.llm.provider != LlmProvider::Failing;
        let job_title = Arc::new(JobTitleService::new(r.job_titles.clone()));
        let projects = Arc::new(r.project_skill());
        let journeys = Arc::new(r.journeys());
        let learned = Arc::new(LearnedService::new(journeys.clone()));
        let user = Arc::new(r.user(projects.clone(), learned.clone()));
        let user_path = Arc::new(UserPathService::new(
            journeys.clone(),
            r.clock.clone(),
            is_ai_configured,
        ));
        let user_gap_item = Arc::new(UserGapItemService::new(journeys.clone(), user_path.clone()));
        let quizzes = Arc::new(r.skill_quiz(journeys.clone()));
        let reports = Arc::new(PathProgressReportService::new(
            journeys.clone(),
            r.clock.clone(),
            is_ai_configured,
        ));
        let user_goal = Arc::new(UserGoalService::new(
            journeys.clone(),
            r.job_titles.clone(),
            projects,
        ));
        let skill_completion = Arc::new(SkillCompletionService::new(
            journeys.clone(),
            r.clock.clone(),
        ));
        let user_role = Arc::new(r.user_role(learned.clone()));
        let demo = DemoJourney {
            roles: user_role.clone(),
            journeys: journeys.clone(),
            goals: user_goal.clone(),
            gap: user_gap_item.clone(),
            paths: user_path.clone(),
            completions: skill_completion.clone(),
        };
        Self {
            skill_content: Arc::new(r.skill_content(journeys.clone())),
            skill_explanation: Arc::new(r.skill_explanation(journeys.clone())),
            user_custom_skill_draft: Arc::new(r.user_custom_skill_draft(journeys.clone())),
            quiz_attempt: Arc::new(QuizAttemptService::new(quizzes.clone())),
            skill_quiz: quizzes,
            path_badge: Arc::new(PathBadgeService::new(journeys.clone(), learned.clone())),
            user_schedule_restart: Arc::new(UserScheduleRestartService::new(
                journeys.clone(),
                reports.clone(),
            )),
            path_progress_report: reports,
            user_gap_preview: Arc::new(UserGapPreviewService::new(user_gap_item.clone())),
            user_gap_item,
            user_path,
            skill_checklist_item: Arc::new(SkillChecklistItemService::new(journeys.clone())),
            skill_completion,
            user_goal_preview: Arc::new(UserGoalPreviewService::new(
                journeys.clone(),
                r.job_titles.clone(),
            )),
            user_goal,
            user_goal_option: Arc::new(UserGoalOptionService::new(
                r.users.clone(),
                r.catalog.clone(),
            )),
            health: Arc::new(HealthService::new(is_ai_configured)),
            skill: Arc::new(SkillService::new(r.skills.clone())),
            home_stack: Arc::new(HomeStackService::new(r.catalog.clone())),
            goal_stack: Arc::new(GoalStackService::new(r.catalog.clone())),
            onboarding_option: Arc::new(OnboardingOptionService),
            onboarding_check: Arc::new(OnboardingCheckService::new(
                r.catalog.clone(),
                r.skills.clone(),
                r.job_titles.clone(),
            )),
            stack_suggestion: Arc::new(StackSuggestionService::new(
                r.catalog.clone(),
                r.llm.clone(),
                r.user_settings.clone(),
            )),
            goal_role: Arc::new(GoalRoleService::new(job_title.clone())),
            job_title,
            user_role,
            user_project: Arc::new(r.user_project(learned.clone())),
            session: Arc::new(SessionService::new(r.sessions, user.clone(), demo)),
            user_setting: Arc::new(UserSettingService::new(r.user_settings)),
            user_skill: Arc::new(UserSkillService::new(
                r.users.clone(),
                r.user_skills.clone(),
                r.skills.clone(),
                r.user_roles,
                r.user_projects,
                learned,
                r.clock,
            )),
            user_skill_option: Arc::new(UserSkillOptionService::new(
                r.users,
                r.user_skills,
                r.skills,
                journeys,
            )),
            user,
        }
    }
}
