//! DTOs for `GET /api/v1/onboarding-options` (route 9).

use serde::Serialize;
use ts_rs::TS;

use crate::services::onboarding_option::OnboardingOptions as Options;

/// The wizard's fixed options.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OnboardingOptionList {
    /// Example descriptions that fill the project box.
    pub project_examples: Vec<String>,
    /// The fewest skills the skills step needs; 0 makes it optional.
    pub min_skills: u32,
}

impl From<Options> for OnboardingOptionList {
    fn from(o: Options) -> Self {
        Self {
            project_examples: o.project_examples,
            min_skills: u32::try_from(o.min_skills).unwrap_or(u32::MAX),
        }
    }
}
