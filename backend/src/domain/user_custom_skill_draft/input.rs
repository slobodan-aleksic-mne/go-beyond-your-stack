//! What the user keeps or writes for a custom skill when adding it to the gap: a description
//! and 2–5 checklist items.

use crate::domain::validation::{DESCRIPTION_MAX, FieldErrors};

/// The longest checklist item.
pub const ITEM_MAX: usize = 120;

/// A custom skill's details as the user sends them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CustomInput {
    /// What the skill is.
    pub description: String,
    /// The checks.
    pub checklist: Vec<String>,
}

impl CustomInput {
    /// The input trimmed (blank items dropped); 422 on `description` or `checklist`.
    pub fn checked(&self) -> Result<Self, FieldErrors> {
        let description = self.description.trim().to_owned();
        let checklist: Vec<String> = (self.checklist.iter())
            .map(|c| c.trim().to_owned())
            .filter(|c| !c.is_empty())
            .collect();
        let mut errors = FieldErrors::default();
        if description.is_empty() || description.chars().count() > DESCRIPTION_MAX {
            errors.add(
                "description",
                "Describe the skill in 1 to 2,000 characters.",
            );
        }
        if !(2..=5).contains(&checklist.len()) {
            errors.add("checklist", "Add 2 to 5 checklist items.");
        } else if checklist.iter().any(|c| c.chars().count() > ITEM_MAX) {
            errors.add(
                "checklist",
                format!("Keep each item under {ITEM_MAX} characters."),
            );
        }
        errors.finish()?;
        Ok(Self {
            description,
            checklist,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(description: &str, checklist: &[&str]) -> CustomInput {
        CustomInput {
            description: description.into(),
            checklist: checklist.iter().map(|c| (*c).into()).collect(),
        }
    }

    #[test]
    fn the_users_words_are_trimmed_and_checked() {
        let ok = input(" Jobs ", &[" Set up ", "", "One job"])
            .checked()
            .unwrap();
        assert_eq!(ok, input("Jobs", &["Set up", "One job"]));
        let e = input("", &["one"]).checked().unwrap_err();
        assert_eq!(
            e.get("description"),
            Some("Describe the skill in 1 to 2,000 characters.")
        );
        assert_eq!(e.get("checklist"), Some("Add 2 to 5 checklist items."));
        let long = "x".repeat(121);
        let e = input("Jobs", &["a", &long]).checked().unwrap_err();
        assert_eq!(
            e.get("checklist"),
            Some("Keep each item under 120 characters.")
        );
        assert!(input("Jobs", &["a"; 6]).checked().is_err());
    }
}
