//! Which skills Profile lists, and in which order inside each group.

use super::UserSkill;

/// Which skills Profile lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SkillFilter {
    /// Every skill.
    #[default]
    All,
    /// The ones on the profile itself.
    Experience,
    /// The ones a learning path taught.
    Path,
}

impl SkillFilter {
    /// Every filter with its label, as the menu lists them.
    pub const ALL: [(Self, &'static str, &'static str); 3] = [
        (Self::All, "all", "All"),
        (Self::Experience, "experience", "From experience"),
        (Self::Path, "path", "Learned on path"),
    ];

    /// The filter named `text`; anything else is the default (`all`).
    #[must_use]
    pub fn parse(text: Option<&str>) -> Self {
        (Self::ALL.iter())
            .find(|(_, id, _)| Some(*id) == text)
            .map_or_else(Self::default, |(filter, _, _)| *filter)
    }
}

/// The order of skills inside each Profile group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SkillSort {
    /// Last used in a role or project (a path skill: this year), then newest added.
    #[default]
    Recent,
    /// Most years first, then best known.
    Years,
    /// Best known first, then most years.
    Level,
}

impl SkillSort {
    /// Every order with its label, as the sort menu lists them.
    pub const ALL: [(Self, &'static str, &'static str); 3] = [
        (Self::Recent, "recent", "Most recent"),
        (Self::Years, "years", "Most years"),
        (Self::Level, "level", "Best known"),
    ];

    /// The order named `text`; anything else is the default (`recent`).
    #[must_use]
    pub fn parse(text: Option<&str>) -> Self {
        Self::ALL
            .iter()
            .find(|(_, id, _)| Some(*id) == text)
            .map_or_else(Self::default, |(sort, _, _)| *sort)
    }

    /// Sorts `items` (in the order their skills were added) by this order; `skill` gives each
    /// item's skill and `last_used` the last year a role or project used it (0 for never).
    pub fn sort<T>(
        self,
        items: &mut [T],
        skill: impl Fn(&T) -> &UserSkill,
        last_used: impl Fn(&T) -> u16,
    ) {
        match self {
            // A stable sort on the reversed list puts the newest added first among equals.
            Self::Recent => {
                items.reverse();
                items.sort_by_key(|item| std::cmp::Reverse(last_used(item)));
            }
            Self::Years => items.sort_by_key(|item| {
                let s = skill(item);
                std::cmp::Reverse((s.years, s.level))
            }),
            Self::Level => items.sort_by_key(|item| {
                let s = skill(item);
                std::cmp::Reverse((s.level, s.years))
            }),
        }
    }
}
