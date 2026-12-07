//! The composition root: the only module that chooses adapters and builds services.
use std::sync::Arc;

use sqlx::PgPool;

use crate::clock::SystemClock;
use crate::config::{Config, LlmProvider};
use crate::domain::stack_catalog::StackCatalog;
use crate::ports::{
    Clock, JobTitleRepository, SessionRepository, SkillRepository, UserProjectRepository,
    UserRepository, UserRoleRepository, UserSettingRepository, UserSkillRepository,
};
use crate::repositories::postgres::{
    PgJobTitleRepository, PgSessionRepository, PgSkillRepository, PgUserProjectRepository,
    PgUserRepository, PgUserRoleRepository, PgUserSettingRepository, PgUserSkillRepository,
};
use crate::services::{
    HealthService, JobTitleService, SessionService, SkillService, UserProjectService,
    UserRoleService, UserService, UserSettingService, UserSkillOptionService, UserSkillService,
};

/// What every handler receives: services only, one field per route file, named like the file
/// (backend/CLAUDE.md "Naming across layers").
#[derive(Debug, Clone)]
pub struct AppState {
    /// `GET /api/health`.
    pub health: Arc<HealthService>,
    /// `/api/v1/skills`.
    pub skill: Arc<SkillService>,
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
}

/// One adapter per port (the repositories and the clock), shared by every service that needs it.
#[derive(Debug, Clone)]
pub struct Repositories {
    /// `users`.
    pub users: Arc<dyn UserRepository>,
    /// The settings columns of `users`.
    pub user_settings: Arc<dyn UserSettingRepository>,
    /// `user_skills`.
    pub user_skills: Arc<dyn UserSkillRepository>,
    /// `sessions`.
    pub sessions: Arc<dyn SessionRepository>,
    /// `skills`.
    pub skills: Arc<dyn SkillRepository>,
    /// `job_titles`.
    pub job_titles: Arc<dyn JobTitleRepository>,
    /// `user_roles`.
    pub user_roles: Arc<dyn UserRoleRepository>,
    /// `user_projects`.
    pub user_projects: Arc<dyn UserProjectRepository>,
    /// The date (tests fix it).
    pub clock: Arc<dyn Clock>,
    /// The stack catalog, read from the seed files at startup.
    pub catalog: Arc<StackCatalog>,
}

impl Repositories {
    /// Postgres repositories over `pool`, with `clock` and `catalog`.
    #[must_use]
    pub fn postgres(pool: &PgPool, clock: Arc<dyn Clock>, catalog: Arc<StackCatalog>) -> Self {
        Self {
            users: Arc::new(PgUserRepository::new(pool.clone())),
            user_settings: Arc::new(PgUserSettingRepository::new(pool.clone())),
            user_skills: Arc::new(PgUserSkillRepository::new(pool.clone())),
            sessions: Arc::new(PgSessionRepository::new(pool.clone())),
            skills: Arc::new(PgSkillRepository::new(pool.clone())),
            job_titles: Arc::new(PgJobTitleRepository::new(pool.clone())),
            user_roles: Arc::new(PgUserRoleRepository::new(pool.clone())),
            user_projects: Arc::new(PgUserProjectRepository::new(pool.clone())),
            clock,
            catalog,
        }
    }
}

impl AppState {
    /// Every service on Postgres over `pool`, with the system clock and `catalog`.
    #[must_use]
    pub fn build(config: &Config, pool: &PgPool, catalog: Arc<StackCatalog>) -> Self {
        Self::with(
            config,
            Repositories::postgres(pool, Arc::new(SystemClock), catalog),
        )
    }

    /// Builds every service on the given repositories (tests pass in-memory ones).
    #[must_use]
    pub fn with(config: &Config, r: Repositories) -> Self {
        let is_ai_configured = config.llm.provider != LlmProvider::Failing;
        let user = Arc::new(UserService::new(
            r.users.clone(),
            r.user_skills.clone(),
            r.skills.clone(),
        ));
        Self {
            health: Arc::new(HealthService::new(is_ai_configured)),
            skill: Arc::new(SkillService::new(r.skills.clone())),
            job_title: Arc::new(JobTitleService::new(r.job_titles.clone())),
            user_role: Arc::new(UserRoleService::new(
                r.users.clone(),
                r.user_roles.clone(),
                r.user_projects.clone(),
                r.user_skills.clone(),
                r.skills.clone(),
                r.job_titles,
                r.clock.clone(),
            )),
            user_project: Arc::new(UserProjectService::new(
                r.users.clone(),
                r.user_roles.clone(),
                r.user_projects.clone(),
                r.user_skills.clone(),
                r.skills.clone(),
                r.clock.clone(),
            )),
            session: Arc::new(SessionService::new(r.sessions, user.clone())),
            user_setting: Arc::new(UserSettingService::new(r.user_settings)),
            user_skill: Arc::new(UserSkillService::new(
                r.users.clone(),
                r.user_skills.clone(),
                r.skills.clone(),
                r.user_roles,
                r.user_projects,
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
