//! The composition root: the only module that chooses adapters and builds services.

use std::sync::Arc;

use crate::config::{Config, LlmProvider};
use crate::services::HealthService;

/// What every handler receives: services only, one field per route file, named like the file
/// (backend/CLAUDE.md "Naming across layers").
#[derive(Debug, Clone)]
pub struct AppState {
    /// `GET /api/health`.
    pub health: Arc<HealthService>,
}

impl AppState {
    /// Builds every service from the configuration.
    #[must_use]
    pub fn build(config: &Config) -> Self {
        let is_ai_configured = config.llm.provider != LlmProvider::Failing;
        Self {
            health: Arc::new(HealthService::new(is_ai_configured)),
        }
    }
}
