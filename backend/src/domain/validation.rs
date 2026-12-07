//! Input limits shared by every use case, and a collector for per-field messages (422).

use std::collections::BTreeMap;

/// Names, titles and search text.
pub const NAME_MAX: usize = 80;
/// Descriptions and other free text.
pub const DESCRIPTION_MAX: usize = 2_000;
/// Skill levels: 1 (basics) to 5 (expert).
pub const LEVELS: std::ops::RangeInclusive<u8> = 1..=5;
/// Years of experience a skill may have.
pub const YEARS: std::ops::RangeInclusive<u8> = 0..=60;

/// `text` on one line: trimmed, every run of whitespace one space (how names are stored).
#[must_use]
pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// One message per invalid field, in a stable order. Empty means valid.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FieldErrors(BTreeMap<String, String>);

impl FieldErrors {
    /// Records a message; the first one for a field wins.
    pub fn add(&mut self, field: &str, message: impl Into<String>) {
        self.0
            .entry(field.to_owned())
            .or_insert_with(|| message.into());
    }

    /// Required text, 1 to `max` characters after trimming.
    pub fn text(&mut self, field: &str, value: &str, max: usize) {
        let length = value.trim().chars().count();
        if length == 0 {
            self.add(field, "This field is required.");
        } else if length > max {
            self.add(field, format!("Use at most {max} characters."));
        }
    }

    /// Adds every message of `other` (the first one for a field still wins).
    pub fn merge(&mut self, other: Self) {
        for (field, message) in other.0 {
            self.add(&field, message);
        }
    }

    /// Whether no field has a message.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Optional text: only the length is checked.
    pub fn optional_text(&mut self, field: &str, value: Option<&str>, max: usize) {
        if value.is_some_and(|text| text.chars().count() > max) {
            self.add(field, format!("Use at most {max} characters."));
        }
    }

    /// A level from 1 to 5.
    pub fn level(&mut self, field: &str, level: u8) {
        if !LEVELS.contains(&level) {
            self.add(field, "Pick a level from 1 to 5.");
        }
    }

    /// Years from 0 to 60.
    pub fn years(&mut self, field: &str, years: u8) {
        if !YEARS.contains(&years) {
            self.add(field, "Use 0 to 60 years.");
        }
    }

    #[must_use]
    /// The message recorded for `field`, if any.
    pub fn get(&self, field: &str) -> Option<&str> {
        self.0.get(field).map(String::as_str)
    }

    #[must_use]
    /// Field name → message, for the 422 body.
    pub fn into_map(self) -> BTreeMap<String, String> {
        self.0
    }

    /// `Ok` when nothing was recorded.
    pub fn finish(self) -> Result<(), Self> {
        if self.0.is_empty() { Ok(()) } else { Err(self) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_input_finishes_clean() {
        let mut errors = FieldErrors::default();
        errors.text("name", "Ana", NAME_MAX);
        errors.optional_text("description", None, DESCRIPTION_MAX);
        errors.level("level", 5);
        errors.years("years", 0);
        assert!(errors.finish().is_ok());
    }

    #[test]
    fn collects_one_message_per_field() {
        let mut errors = FieldErrors::default();
        errors.text("name", "   ", NAME_MAX);
        errors.text("name", &"x".repeat(81), NAME_MAX);
        errors.level("level", 0);
        errors.years("years", 61);
        errors.optional_text("description", Some(&"x".repeat(2_001)), DESCRIPTION_MAX);
        let errors = errors.finish().unwrap_err();
        assert_eq!(errors.get("name"), Some("This field is required."));
        assert_eq!(errors.into_map().len(), 4);
    }

    #[test]
    fn a_merge_keeps_the_first_message_per_field() {
        let mut errors = FieldErrors::default();
        assert!(errors.is_empty());
        errors.add("goal", "first");
        let mut other = FieldErrors::default();
        other.add("goal", "second");
        other.add("name", "named");
        errors.merge(other);
        assert!(!errors.is_empty());
        assert_eq!(
            (errors.get("goal"), errors.get("name")),
            (Some("first"), Some("named"))
        );
    }

    #[test]
    fn a_name_is_kept_on_one_line() {
        assert_eq!(one_line("  Oban \n  Pro "), "Oban Pro");
    }

    #[test]
    fn counts_characters_not_bytes() {
        let mut errors = FieldErrors::default();
        errors.text("name", &"é".repeat(NAME_MAX), NAME_MAX);
        assert!(errors.finish().is_ok());
    }
}
