//! A skill on the user's profile: how well they know it (level 1–5) and for how long.

use crate::domain::SkillId;
use crate::domain::validation::FieldErrors;

/// One profile skill, with the skill's name for display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserSkill {
    /// The skill.
    pub skill_id: SkillId,
    /// The skill's name.
    pub name: String,
    /// 1 (basics) to 5 (expert).
    pub level: u8,
    /// Years of experience, 0 to 60.
    pub years: u8,
}

/// What the user sends for one skill: which one, its level and its years.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserSkillInput {
    /// The skill.
    pub skill_id: SkillId,
    /// 1 to 5.
    pub level: u8,
    /// 0 to 60.
    pub years: u8,
}

/// The words for levels 1 to 5.
const LEVEL_WORDS: [&str; 5] = ["Basics", "Working", "Solid", "Strong", "Expert"];

/// "Strong" for level 4; levels outside 1–5 (never stored) read as "".
#[must_use]
pub fn level_word(level: u8) -> &'static str {
    usize::from(level)
        .checked_sub(1)
        .and_then(|index| LEVEL_WORDS.get(index))
        .copied()
        .unwrap_or_default()
}

/// Checks a list of skills: each level and years in range, no skill twice. Fields are keyed
/// by skill (`level:<id>`, `years:<id>`), so the form marks the right row.
pub fn check_inputs(inputs: &[UserSkillInput], errors: &mut FieldErrors) {
    let mut seen = std::collections::HashSet::new();
    for input in inputs {
        let id = input.skill_id.0;
        errors.level(&format!("level:{id}"), input.level);
        errors.years(&format!("years:{id}"), input.years);
        if !seen.insert(input.skill_id) {
            errors.add("skills", "Each skill can be added once.");
        }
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

/// The warning a removal needs ("Django and Flask build on it and will be removed too.");
/// `None` when nothing builds on the skill.
#[must_use]
pub fn remove_warning(names: &[&str]) -> Option<String> {
    let (last, rest) = names.split_last()?;
    let joined = if rest.is_empty() {
        (*last).to_owned()
    } else {
        format!("{} and {last}", rest.join(", "))
    };
    let verb = if rest.is_empty() { "builds" } else { "build" };
    Some(format!("{joined} {verb} on it and will be removed too."))
}

/// The skill the user knows best: highest level, then most years; `None` for no skills.
#[must_use]
pub fn strongest(skills: &[UserSkill]) -> Option<&UserSkill> {
    skills.iter().max_by_key(|skill| (skill.level, skill.years))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skill(name: &str, level: u8, years: u8) -> UserSkill {
        UserSkill {
            skill_id: SkillId::new_custom(),
            name: name.into(),
            level,
            years,
        }
    }

    #[test]
    fn sorts_parse_with_recent_as_the_default() {
        assert_eq!(SkillSort::parse(Some("years")), SkillSort::Years);
        assert_eq!(SkillSort::parse(Some("level")), SkillSort::Level);
        assert_eq!(SkillSort::parse(Some("other")), SkillSort::Recent);
        assert_eq!(SkillSort::parse(None), SkillSort::Recent);
    }

    #[test]
    fn each_sort_orders_the_skills_its_way() {
        let added = [
            skill("Git", 4, 6),
            skill("Python", 5, 2),
            skill("Docker", 3, 9),
        ];
        let names = |sort: SkillSort, last_used: fn(&UserSkill) -> u16| {
            let mut skills = added.clone();
            sort.sort(&mut skills, |s| s, last_used);
            skills.into_iter().map(|s| s.name).collect::<Vec<_>>()
        };
        assert_eq!(names(SkillSort::Years, |_| 0), ["Docker", "Git", "Python"]);
        assert_eq!(names(SkillSort::Level, |_| 0), ["Python", "Git", "Docker"]);
        assert_eq!(names(SkillSort::Recent, |_| 0), ["Docker", "Python", "Git"]);
        let git_last = |s: &UserSkill| if s.name == "Git" { 2026 } else { 2020 };
        assert_eq!(
            names(SkillSort::Recent, git_last),
            ["Git", "Docker", "Python"]
        );
    }

    #[test]
    fn the_remove_warning_names_what_builds_on_the_skill() {
        assert_eq!(remove_warning(&[]), None);
        assert_eq!(
            remove_warning(&["Django"]).unwrap(),
            "Django builds on it and will be removed too."
        );
        assert_eq!(
            remove_warning(&["Django", "FastAPI", "Flask"]).unwrap(),
            "Django, FastAPI and Flask build on it and will be removed too."
        );
    }

    #[test]
    fn level_words_cover_one_to_five_only() {
        assert_eq!(level_word(1), "Basics");
        assert_eq!(level_word(5), "Expert");
        assert_eq!(level_word(0), "");
        assert_eq!(level_word(6), "");
    }

    #[test]
    fn the_strongest_skill_breaks_ties_by_years() {
        let skills = [
            skill("Git", 4, 6),
            skill("Python", 4, 7),
            skill("Docker", 3, 9),
        ];
        assert_eq!(strongest(&skills).map(|s| s.name.as_str()), Some("Python"));
        assert_eq!(strongest(&[]), None);
    }

    #[test]
    fn inputs_out_of_range_or_twice_are_errors_on_their_row() {
        let id = SkillId::new_custom();
        let input = |level, years| UserSkillInput {
            skill_id: id,
            level,
            years,
        };
        let mut errors = FieldErrors::default();
        check_inputs(&[input(1, 0), input(5, 60)], &mut errors);
        assert_eq!(errors.get("skills"), Some("Each skill can be added once."));
        let mut errors = FieldErrors::default();
        check_inputs(&[input(0, 61)], &mut errors);
        assert!(errors.get(&format!("level:{}", id.0)).is_some());
        assert!(errors.get(&format!("years:{}", id.0)).is_some());
        let mut errors = FieldErrors::default();
        check_inputs(&[input(3, 1)], &mut errors);
        assert!(errors.finish().is_ok());
    }
}
