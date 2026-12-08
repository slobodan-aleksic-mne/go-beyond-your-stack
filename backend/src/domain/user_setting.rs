//! The user's settings: the AI assistance switch and the study plan (hours a day, study days).
//! Each is changed on its own; a study setting starts the plan again from today.

use std::str::FromStr;

use crate::domain::StudyTime;
use crate::domain::validation::FieldErrors;

/// The hours a day the plan offers.
pub const HOUR_CHOICES: [StudyTime; 6] = [
    StudyTime::HALF_HOUR,
    StudyTime::from_hours(1),
    StudyTime::from_minutes(90),
    StudyTime::from_hours(2),
    StudyTime::from_hours(3),
    StudyTime::from_hours(4),
];
/// Weekdays as numbers (0 = Sunday), Monday first as the day chips show them.
pub const WEEK_ORDER: [u8; 7] = [1, 2, 3, 4, 5, 6, 0];
/// Short weekday names by number (0 = Sunday).
const DAY_LABELS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// Which setting (`ai-assistance`, `study-hours`, `study-days` in the URL).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingId {
    /// On: AI content where it helps. Off: every AI spot shows its labelled fallback.
    AiAssistance,
    /// Hours a day, one of [`HOUR_CHOICES`].
    StudyHours,
    /// The weekdays the user studies.
    StudyDays,
}

/// A setting id the API does not have (404).
#[derive(Debug, thiserror::Error)]
#[error("unknown setting")]
pub struct UnknownSetting;

impl FromStr for SettingId {
    type Err = UnknownSetting;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "ai-assistance" => Ok(Self::AiAssistance),
            "study-hours" => Ok(Self::StudyHours),
            "study-days" => Ok(Self::StudyDays),
            _ => Err(UnknownSetting),
        }
    }
}

/// A new value as sent: its type is checked against the setting.
#[derive(Debug, Clone, PartialEq)]
pub enum SettingValue {
    /// `true` or `false`.
    Flag(bool),
    /// A number.
    Number(f64),
    /// A list of numbers.
    List(Vec<f64>),
}

/// All of a user's settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserSettings {
    /// The AI assistance switch.
    pub ai_assistance: bool,
    /// Hours a day.
    pub study_hours: StudyTime,
    /// Study days, sorted (0 = Sunday).
    pub study_days: Vec<u8>,
}

impl Default for UserSettings {
    /// AI on, 1.5 hours a day, Monday to Friday.
    fn default() -> Self {
        Self {
            ai_assistance: true,
            study_hours: StudyTime::from_minutes(90),
            study_days: vec![1, 2, 3, 4, 5],
        }
    }
}

impl UserSettings {
    /// The plan's study time a week.
    #[must_use]
    pub fn per_week(&self) -> StudyTime {
        self.study_days.iter().map(|_| self.study_hours).sum()
    }

    /// Sets one setting; a value of the wrong type or out of range is a field error on `value`.
    #[allow(
        clippy::float_cmp,
        reason = "a value must equal a choice exactly; the choices are exact in binary"
    )]
    pub fn apply(&mut self, id: SettingId, value: SettingValue) -> Result<(), FieldErrors> {
        let mut errors = FieldErrors::default();
        match (id, value) {
            (SettingId::AiAssistance, SettingValue::Flag(on)) => self.ai_assistance = on,
            (SettingId::AiAssistance, _) => errors.add("value", "Send true or false."),
            (SettingId::StudyHours, SettingValue::Number(hours)) => {
                match HOUR_CHOICES.iter().find(|&&h| f64::from(h) == hours) {
                    Some(&hours) => self.study_hours = hours,
                    None => errors.add("value", "Pick one of the hour choices."),
                }
            }
            (SettingId::StudyDays, SettingValue::List(days)) => match study_days(&days) {
                Some(days) => self.study_days = days,
                None => errors.add("value", "Pick at least one study day."),
            },
            (SettingId::StudyHours | SettingId::StudyDays, _) => {
                errors.add("value", "Pick from the choices.");
            }
        }
        errors.finish()
    }
}

/// Distinct whole weekdays 0–6, sorted; `None` for an empty list or any other number.
#[allow(
    clippy::float_cmp,
    reason = "a value must equal a choice exactly; the choices are exact in binary"
)]
fn study_days(days: &[f64]) -> Option<Vec<u8>> {
    let mut sorted: Vec<u8> = Vec::with_capacity(days.len());
    for &day in days {
        let day = WEEK_ORDER.into_iter().find(|&d| f64::from(d) == day)?;
        if sorted.contains(&day) {
            return None;
        }
        sorted.push(day);
    }
    sorted.sort_unstable();
    (!sorted.is_empty()).then_some(sorted)
}

/// "Mon" for 1; numbers outside 0–6 read as "".
#[must_use]
pub fn day_label(day: u8) -> &'static str {
    DAY_LABELS
        .get(usize::from(day))
        .copied()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn applied(id: SettingId, value: SettingValue) -> Result<UserSettings, FieldErrors> {
        let mut settings = UserSettings::default();
        settings.apply(id, value).map(|()| settings)
    }

    #[test]
    fn ids_parse_from_the_url() {
        assert_eq!(
            "study-days".parse::<SettingId>().unwrap(),
            SettingId::StudyDays
        );
        assert_eq!(
            "ai-assistance".parse::<SettingId>().unwrap(),
            SettingId::AiAssistance
        );
        assert_eq!(
            "study-hours".parse::<SettingId>().unwrap(),
            SettingId::StudyHours
        );
        assert_eq!(
            "theme".parse::<SettingId>().unwrap_err().to_string(),
            "unknown setting"
        );
    }

    #[test]
    fn each_setting_takes_its_own_kind_of_value() {
        let off = applied(SettingId::AiAssistance, SettingValue::Flag(false)).unwrap();
        assert!(!off.ai_assistance);
        let hours = applied(SettingId::StudyHours, SettingValue::Number(4.0)).unwrap();
        assert_eq!(hours.study_hours, StudyTime::from_hours(4));
        assert_eq!(hours.per_week(), StudyTime::from_hours(20));
        let days = SettingValue::List(vec![6.0, 0.0, 3.0]);
        assert_eq!(
            applied(SettingId::StudyDays, days).unwrap().study_days,
            [0, 3, 6]
        );
    }

    #[test]
    fn wrong_types_and_values_are_field_errors() {
        let cases = [
            (
                SettingId::AiAssistance,
                SettingValue::Number(1.0),
                "Send true or false.",
            ),
            (
                SettingId::StudyHours,
                SettingValue::Number(2.5),
                "Pick one of the hour choices.",
            ),
            (
                SettingId::StudyHours,
                SettingValue::Flag(true),
                "Pick from the choices.",
            ),
            (
                SettingId::StudyDays,
                SettingValue::Number(1.0),
                "Pick from the choices.",
            ),
            (
                SettingId::StudyDays,
                SettingValue::List(vec![]),
                "Pick at least one study day.",
            ),
            (
                SettingId::StudyDays,
                SettingValue::List(vec![7.0]),
                "Pick at least one study day.",
            ),
            (
                SettingId::StudyDays,
                SettingValue::List(vec![1.5]),
                "Pick at least one study day.",
            ),
            (
                SettingId::StudyDays,
                SettingValue::List(vec![2.0, 2.0]),
                "Pick at least one study day.",
            ),
        ];
        for (id, value, message) in cases {
            let errors = applied(id, value.clone()).unwrap_err();
            assert_eq!(errors.get("value"), Some(message), "{id:?} {value:?}");
        }
    }

    #[test]
    fn labels_read_as_the_chips_show_them() {
        assert_eq!(day_label(0), "Sun");
        assert_eq!(day_label(1), "Mon");
        assert_eq!(day_label(7), "");
    }
}
