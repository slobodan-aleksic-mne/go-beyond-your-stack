//! `HealthService`: whether the API runs and whether an AI provider is configured.

/// What `GET /api/health` reports. Whether AI assistance is on for a user is that user's
/// `ai-assistance` setting, not part of health.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HealthReport {
    /// A provider that can answer is configured (`LLM_PROVIDER` real or fake, not failing).
    pub is_ai_configured: bool,
}

/// Answers the health check from what was configured at startup; it touches no port.
#[derive(Debug)]
pub struct HealthService {
    is_ai_configured: bool,
}

impl HealthService {
    /// A service that reports `is_ai_configured` on every check.
    #[must_use]
    pub fn new(is_ai_configured: bool) -> Self {
        Self { is_ai_configured }
    }

    /// The current health.
    #[must_use]
    pub fn get(&self) -> HealthReport {
        HealthReport {
            is_ai_configured: self.is_ai_configured,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_what_was_configured() {
        assert!(HealthService::new(true).get().is_ai_configured);
        assert!(!HealthService::new(false).get().is_ai_configured);
    }
}
