//! The composition root: the only module that chooses adapters and builds services.

use std::sync::Arc;

use crate::config::{Config, LlmProvider};
use crate::services::{
    GoalRoleService, GoalStackService, HealthService, HomeStackService, JobTitleService,
    PathBadgeService, PathProgressReportService, SessionService, SkillChecklistItemService,
    SkillCompletionService, SkillContentService, SkillService, UserGapItemService,
    UserGapPreviewService, UserGoalOptionService, UserGoalPreviewService, UserGoalService,
    UserPathService, UserProjectService, UserRoleService, UserScheduleRestartService, UserService,
    UserSettingService, UserSkillOptionService, UserSkillService,
};

mod build;
mod llm;
mod repositories;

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
    /// `/api/v1/users/{user_id}/gap-previews`.
    pub user_gap_preview: Arc<UserGapPreviewService>,
    /// `/api/v1/users/{user_id}/paths`.
    pub user_path: Arc<UserPathService>,
    /// `…/paths/{path_id}/badges`.
    pub path_badge: Arc<PathBadgeService>,
    /// `…/paths/{path_id}/progress-reports`.
    pub path_progress_report: Arc<PathProgressReportService>,
    /// `/api/v1/users/{user_id}/schedule-restarts`.
    pub user_schedule_restart: Arc<UserScheduleRestartService>,
}

impl AppState {
    /// Builds every service on the given repositories (tests pass in-memory ones).
    #[must_use]
    pub fn with(config: &Config, r: Repositories) -> Self {
        let is_ai_configured = config.llm.provider != LlmProvider::Failing;
        let job_title = Arc::new(JobTitleService::new(r.job_titles.clone()));
        let user = Arc::new(UserService::new(
            r.users.clone(),
            r.user_skills.clone(),
            r.skills.clone(),
        ));
        let journeys = Arc::new(r.journeys());
        let user_path = Arc::new(UserPathService::new(journeys.clone()));
        let user_gap_item = Arc::new(UserGapItemService::new(journeys.clone(), user_path.clone()));
        let reports = Arc::new(PathProgressReportService::new(
            journeys.clone(),
            r.clock.clone(),
        ));
        Self {
            skill_content: Arc::new(r.skill_content(journeys.clone())),
            path_badge: Arc::new(PathBadgeService::new(journeys.clone())),
            user_schedule_restart: Arc::new(UserScheduleRestartService::new(
                journeys.clone(),
                reports.clone(),
            )),
            path_progress_report: reports,
            user_gap_preview: Arc::new(UserGapPreviewService::new(user_gap_item.clone())),
            user_gap_item,
            user_path,
            skill_checklist_item: Arc::new(SkillChecklistItemService::new(journeys.clone())),
            skill_completion: Arc::new(SkillCompletionService::new(
                journeys.clone(),
                r.user_projects.clone(),
                r.clock.clone(),
            )),
            user_goal_preview: Arc::new(UserGoalPreviewService::new(
                journeys.clone(),
                r.job_titles.clone(),
            )),
            user_goal: Arc::new(UserGoalService::new(journeys, r.job_titles.clone())),
            user_goal_option: Arc::new(UserGoalOptionService::new(
                r.users.clone(),
                r.catalog.clone(),
            )),
            health: Arc::new(HealthService::new(is_ai_configured)),
            skill: Arc::new(SkillService::new(r.skills.clone())),
            home_stack: Arc::new(HomeStackService::new(r.catalog.clone())),
            goal_stack: Arc::new(GoalStackService::new(r.catalog.clone())),
            goal_role: Arc::new(GoalRoleService::new(job_title.clone())),
            job_title,
            user_role: Arc::new(r.user_role()),
            user_project: Arc::new(r.user_project()),
            session: Arc::new(SessionService::new(r.sessions, user.clone())),
            user_setting: Arc::new(UserSettingService::new(r.user_settings)),
            user_skill: Arc::new(UserSkillService::new(
                r.users.clone(),
                r.user_skills.clone(),
                r.skills.clone(),
                r.user_roles,
                r.user_projects,
                r.skill_completions,
                r.clock,
            )),
            user_skill_option: Arc::new(UserSkillOptionService::new(
                r.users,
                r.user_skills,
                r.skills,
            )),
            user,
        }
    }
}
