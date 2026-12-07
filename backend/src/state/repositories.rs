//! One adapter per port, chosen here and shared by every service that needs it.

use std::sync::Arc;

use sqlx::PgPool;

use crate::clock::SystemClock;
use crate::config::Config;
use crate::domain::stack_catalog::StackCatalog;
use crate::ports::{
    Clock, JobTitleRepository, LlmClient, SessionRepository, SkillCompletionRepository,
    SkillRepository, UserGapItemRepository, UserGoalRepository, UserPathRepository,
    UserProjectRepository, UserRepository, UserRoleRepository, UserSettingRepository,
    UserSkillRepository,
};
use crate::repositories::postgres::{
    PgJobTitleRepository, PgSessionRepository, PgSkillCompletionRepository, PgSkillRepository,
    PgUserGapItemRepository, PgUserGoalRepository, PgUserPathRepository, PgUserProjectRepository,
    PgUserRepository, PgUserRoleRepository, PgUserSettingRepository, PgUserSkillRepository,
};
use crate::services::journey::Journeys;
use crate::services::{UserProjectService, UserRoleService};
use crate::state::AppState;
use crate::state::llm::llm_client;

/// One adapter per port (the repositories, the clock and the model), shared by every service that needs it.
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
    /// `user_goals`.
    pub user_goals: Arc<dyn UserGoalRepository>,
    /// `user_gap_items`.
    pub user_gap_items: Arc<dyn UserGapItemRepository>,
    /// `user_paths` and their steps.
    pub user_paths: Arc<dyn UserPathRepository>,
    /// `skill_completions`.
    pub skill_completions: Arc<dyn SkillCompletionRepository>,
    /// The date (tests fix it).
    pub clock: Arc<dyn Clock>,
    /// The stack catalog, read from the seed files at startup.
    pub catalog: Arc<StackCatalog>,
    /// The model, behind `ResilientLlm`.
    pub llm: Arc<dyn LlmClient>,
}

impl Repositories {
    /// Postgres repositories over `pool`, with `clock`, `catalog` and `llm`.
    #[must_use]
    pub fn postgres(
        pool: &PgPool,
        clock: Arc<dyn Clock>,
        catalog: Arc<StackCatalog>,
        llm: Arc<dyn LlmClient>,
    ) -> Self {
        Self {
            users: Arc::new(PgUserRepository::new(pool.clone())),
            user_settings: Arc::new(PgUserSettingRepository::new(pool.clone())),
            user_skills: Arc::new(PgUserSkillRepository::new(pool.clone())),
            sessions: Arc::new(PgSessionRepository::new(pool.clone())),
            skills: Arc::new(PgSkillRepository::new(pool.clone())),
            job_titles: Arc::new(PgJobTitleRepository::new(pool.clone())),
            user_roles: Arc::new(PgUserRoleRepository::new(pool.clone())),
            user_projects: Arc::new(PgUserProjectRepository::new(pool.clone())),
            user_goals: Arc::new(PgUserGoalRepository::new(pool.clone())),
            user_gap_items: Arc::new(PgUserGapItemRepository::new(pool.clone())),
            user_paths: Arc::new(PgUserPathRepository::new(pool.clone())),
            skill_completions: Arc::new(PgSkillCompletionRepository::new(pool.clone())),
            clock,
            catalog,
            llm,
        }
    }

    /// The ports every journey service reads through.
    #[must_use]
    pub fn journeys(&self) -> Journeys {
        Journeys {
            users: self.users.clone(),
            settings: self.user_settings.clone(),
            user_skills: self.user_skills.clone(),
            skills: self.skills.clone(),
            goals: self.user_goals.clone(),
            gap_items: self.user_gap_items.clone(),
            paths: self.user_paths.clone(),
            completions: self.skill_completions.clone(),
            catalog: self.catalog.clone(),
        }
    }

    /// The job (role) service.
    #[must_use]
    pub fn user_role(&self) -> UserRoleService {
        UserRoleService::new(
            self.users.clone(),
            self.user_roles.clone(),
            self.user_projects.clone(),
            self.user_skills.clone(),
            self.skills.clone(),
            self.job_titles.clone(),
            self.clock.clone(),
        )
    }

    /// The project service.
    #[must_use]
    pub fn user_project(&self) -> UserProjectService {
        UserProjectService::new(
            self.users.clone(),
            self.user_roles.clone(),
            self.user_projects.clone(),
            self.user_skills.clone(),
            self.skills.clone(),
            self.clock.clone(),
        )
    }
}

impl AppState {
    /// Every service on Postgres over `pool`, with the system clock and `catalog`.
    #[must_use]
    pub fn build(config: &Config, pool: &PgPool, catalog: Arc<StackCatalog>) -> Self {
        Self::with(
            config,
            Repositories::postgres(
                pool,
                Arc::new(SystemClock),
                catalog,
                llm_client(&config.llm),
            ),
        )
    }
}
