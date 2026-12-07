//! The composition root: the only module that chooses adapters and builds services.

use std::sync::Arc;

use sqlx::PgPool;

use crate::config::{Config, LlmProvider};
use crate::repositories::postgres::{
    PgSessionRepository, PgSkillRepository, PgUserRepository, PgUserSettingRepository,
    PgUserSkillRepository,
};
use crate::services::{HealthService, SessionService, UserService, UserSettingService};

/// What every handler receives: services only, one field per route file, named like the file
/// (backend/CLAUDE.md "Naming across layers").
#[derive(Debug, Clone)]
pub struct AppState {
    /// `GET /api/health`.
    pub health: Arc<HealthService>,
    /// `/api/v1/users`.
    pub user: Arc<UserService>,
    /// `/api/v1/sessions`.
    pub session: Arc<SessionService>,
    /// `/api/v1/users/{user_id}/settings`.
    pub user_setting: Arc<UserSettingService>,
}

impl AppState {
    /// Builds every service on Postgres repositories over `pool`.
    #[must_use]
    pub fn build(config: &Config, pool: &PgPool) -> Self {
        let is_ai_configured = config.llm.provider != LlmProvider::Failing;
        let user = Arc::new(UserService::new(
            Arc::new(PgUserRepository::new(pool.clone())),
            Arc::new(PgUserSkillRepository::new(pool.clone())),
            Arc::new(PgSkillRepository::new(pool.clone())),
        ));
        Self {
            health: Arc::new(HealthService::new(is_ai_configured)),
            session: Arc::new(SessionService::new(
                Arc::new(PgSessionRepository::new(pool.clone())),
                user.clone(),
            )),
            user_setting: Arc::new(UserSettingService::new(Arc::new(
                PgUserSettingRepository::new(pool.clone()),
            ))),
            user,
        }
    }
}
