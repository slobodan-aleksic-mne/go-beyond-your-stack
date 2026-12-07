//! DTOs for `GET /api/health` (route 1).

use serde::Serialize;
use ts_rs::TS;

use crate::services::health::HealthReport;

/// The health check: the API answers, and whether AI can be used at all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Health {
    /// Always `ok` when the API answers.
    pub status: HealthStatus,
    /// `online` when a provider is configured; the header chip shows "AI offline" otherwise.
    pub ai: AiAvailability,
}

/// The API's own state; only `ok` exists (no answer means down).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum HealthStatus {
    /// The API answers.
    Ok,
}

/// Whether an AI provider is configured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum AiAvailability {
    /// A real or fake provider answers.
    Online,
    /// The failing provider: every AI spot shows its labelled fallback.
    Unavailable,
}

impl From<HealthReport> for Health {
    fn from(report: HealthReport) -> Self {
        let ai = if report.is_ai_configured {
            AiAvailability::Online
        } else {
            AiAvailability::Unavailable
        };
        Self {
            status: HealthStatus::Ok,
            ai,
        }
    }
}
