//! `OnboardingOptionService`: what the wizard needs before the user types anything (route 9).

use crate::domain::user_goal::PROJECT_EXAMPLES;

/// The wizard's fixed options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnboardingOptions {
    /// Example descriptions that fill the project box.
    pub project_examples: Vec<String>,
    /// The fewest skills the skills step needs; 0 makes it optional.
    pub min_skills: usize,
}

/// The onboarding options use case.
#[derive(Debug, Default)]
pub struct OnboardingOptionService;

impl OnboardingOptionService {
    /// The wizard's options: the project examples, and skills are optional (a newcomer has none).
    #[must_use]
    pub fn list(&self) -> OnboardingOptions {
        OnboardingOptions {
            project_examples: PROJECT_EXAMPLES.map(str::to_owned).to_vec(),
            min_skills: 0,
        }
    }
}
