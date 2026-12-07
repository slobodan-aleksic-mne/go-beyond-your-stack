//! The composition root: the only module that chooses adapters and builds services.

use std::sync::Arc;

use sqlx::PgPool;

use crate::config::{Config, LlmProvider};
use crate::ports::{
    SessionRepository, SkillRepository, UserRepository, UserSettingRepository, UserSkillRepository,
};
use crate::repositories::postgres::{
    PgSessionRepository, PgSkillRepository, PgUserRepository, PgUserSettingRepository,
    PgUserSkillRepository,
};
use crate::services::{
    HealthService, SessionService, SkillService, UserService, UserSettingService,
    UserSkillOptionService, UserSkillService,
};

/// What every handler receives: services only, one field per route file, named like the file
/// (backend/CLAUDE.md "Naming across layers").
#[derive(Debug, Clone)]
pub struct AppState {
    /// `GET /api/health`.
    pub health: Arc<HealthService>,
    /// `/api/v1/skills`.
    pub skill: Arc<SkillService>,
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
}

/// One adapter per port, shared by every service that needs it.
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
}

impl AppState {
    /// Builds every service on Postgres repositories over `pool`.
    #[must_use]
    pub fn build(config: &Config, pool: &PgPool) -> Self {
        let repositories = Repositories {
            users: Arc::new(PgUserRepository::new(pool.clone())),
            user_settings: Arc::new(PgUserSettingRepository::new(pool.clone())),
            user_skills: Arc::new(PgUserSkillRepository::new(pool.clone())),
            sessions: Arc::new(PgSessionRepository::new(pool.clone())),
            skills: Arc::new(PgSkillRepository::new(pool.clone())),
        };
        Self::with(config, repositories)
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
            session: Arc::new(SessionService::new(r.sessions, user.clone())),
            user_setting: Arc::new(UserSettingService::new(r.user_settings)),
            user_skill: Arc::new(UserSkillService::new(
                r.users.clone(),
                r.user_skills.clone(),
                r.skills.clone(),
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
