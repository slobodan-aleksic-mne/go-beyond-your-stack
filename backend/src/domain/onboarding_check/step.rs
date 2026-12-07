//! The onboarding wizard's four steps and their ids in the API.

/// A wizard step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WizardStep {
    /// The user's name.
    Name,
    /// The home stack.
    Home,
    /// The skills.
    Skills,
    /// The goal.
    Goal,
}

impl WizardStep {
    /// Every step, in order.
    pub const ALL: [Self; 4] = [Self::Name, Self::Home, Self::Skills, Self::Goal];

    /// Its id in the API.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Home => "home",
            Self::Skills => "skills",
            Self::Goal => "goal",
        }
    }

    /// The step named `id`, if any.
    #[must_use]
    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.as_str() == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_have_ids_in_order() {
        let ids: Vec<_> = WizardStep::ALL.iter().map(|s| s.as_str()).collect();
        assert_eq!(ids, ["name", "home", "skills", "goal"]);
        assert_eq!(WizardStep::parse("goal"), Some(WizardStep::Goal));
        assert_eq!(WizardStep::parse("cv"), None);
    }
}
