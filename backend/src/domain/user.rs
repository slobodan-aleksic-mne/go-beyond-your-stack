//! A user (no accounts: a saved profile) and what the profile header says about them.

use crate::domain::UserId;
use crate::domain::learned::Aim;
use crate::domain::user_skill::{UserSkill, level_word, strongest};
use crate::domain::validation::{FieldErrors, NAME_MAX};

/// The longest home stack chain label ("JavaScript / TypeScript / Angular").
pub const HOME_STACK_MAX: usize = 120;

/// A saved profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    /// The user's id.
    pub id: UserId,
    /// What the user is called, 1–80 characters, trimmed.
    pub name: String,
    /// The home stack chain ("Python / Django"); `None` for a newcomer.
    pub home_stack: Option<String>,
}

/// One of the four facts under the profile header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserFact {
    /// "Experience".
    pub label: String,
    /// "6 years".
    pub value: String,
    /// "in Python / Django".
    pub note: String,
}

/// A checked, trimmed name; an empty or too long one is a field error on `name`.
pub fn checked_name(name: &str) -> Result<String, FieldErrors> {
    let mut errors = FieldErrors::default();
    errors.text("name", name, NAME_MAX);
    errors.finish()?;
    Ok(name.trim().to_owned())
}

/// The profile's facts: experience, home skills, skills learned on a path, the strongest skill.
#[must_use]
pub fn facts(user: &User, skills: &[UserSkill], learned: usize) -> Vec<UserFact> {
    let fact = |label: &str, value: String, note: String| UserFact {
        label: label.into(),
        value,
        note,
    };
    let years = skills.iter().map(|skill| skill.years).max().unwrap_or(0);
    let unit = if years == 1 { "year" } else { "years" };
    let note = user.home_stack.as_ref().map_or_else(
        || "across your roles".to_owned(),
        |home| format!("in {home}"),
    );
    let (best, best_note) = strongest(skills).map_or_else(
        || ("None yet".to_owned(), "add a skill".to_owned()),
        |skill| {
            let word = level_word(skill.level);
            let note = format!("level {} of 5", skill.level);
            (format!("{} · {word}", skill.name), note)
        },
    );
    vec![
        fact("Experience", format!("{years} {unit}"), note),
        fact(
            "Home skills",
            skills.len().to_string(),
            "from your own experience".into(),
        ),
        fact(
            "Learned on the path",
            learned.to_string(),
            "levels you set".into(),
        ),
        fact("Strongest", best, best_note),
    ]
}

/// The header line: what the user aims for ("Moving from Django to Phoenix."), or an invitation
/// to choose a goal, the first or the next.
#[must_use]
pub fn tagline(aim: Option<&Aim>) -> String {
    match aim {
        Some(Aim::Open(aim)) => {
            format!("{aim} Your profile drives the gap, the path and the coach.")
        }
        Some(Aim::Finished(title)) => {
            format!("{title} is complete. Choose your next goal to keep going beyond your stack.")
        }
        None => "Choose a goal: your profile drives the gap, the path and the coach.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::SkillId;

    fn user(home_stack: Option<&str>) -> User {
        User {
            id: UserId::new(),
            name: "Ana".into(),
            home_stack: home_stack.map(Into::into),
        }
    }

    fn skill(name: &str, level: u8, years: u8) -> UserSkill {
        UserSkill {
            skill_id: SkillId::new_custom(),
            name: name.into(),
            level,
            years,
        }
    }

    #[test]
    fn names_are_trimmed_and_limited() {
        assert_eq!(checked_name("  Ana ").unwrap(), "Ana");
        assert!(checked_name(" ").unwrap_err().get("name").is_some());
        assert!(checked_name(&"x".repeat(81)).is_err());
        assert!(checked_name(&"x".repeat(80)).is_ok());
    }

    #[test]
    fn facts_describe_the_profile() {
        let skills = [skill("Python", 4, 6), skill("Docker", 3, 3)];
        let facts = facts(&user(Some("Python / Django")), &skills, 2);
        let values: Vec<_> = facts
            .iter()
            .map(|f| (f.value.as_str(), f.note.as_str()))
            .collect();
        assert_eq!(
            values,
            [
                ("6 years", "in Python / Django"),
                ("2", "from your own experience"),
                ("2", "levels you set"),
                ("Python · Strong", "level 4 of 5"),
            ]
        );
    }

    #[test]
    fn an_empty_profile_has_plain_facts() {
        let facts = facts(&user(None), &[], 0);
        assert_eq!(facts[0].value, "0 years");
        assert_eq!(facts[0].note, "across your roles");
        assert_eq!(facts[3].value, "None yet");
        assert_eq!(facts[3].note, "add a skill");
        let one = super::facts(&user(None), &[skill("Go", 1, 1)], 0);
        assert_eq!(one[0].value, "1 year");
    }

    #[test]
    fn the_tagline_follows_the_goal() {
        let moving = Aim::Open("Moving from Django to Phoenix.".into());
        assert!(tagline(Some(&moving)).starts_with("Moving from Django to Phoenix. Your"));
        let done = Aim::Finished("Rust / Axum".into());
        assert!(tagline(Some(&done)).starts_with("Rust / Axum is complete. Choose"));
        assert!(tagline(None).starts_with("Choose a goal"));
    }
}
