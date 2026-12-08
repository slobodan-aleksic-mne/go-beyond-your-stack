//! DTOs for `/api/v1/users/{user_id}/settings` (routes 19–20): the AI assistance switch and the
//! study plan, each with the choices it offers.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::domain::user_setting::{HOUR_CHOICES, WEEK_ORDER, day_label};
use crate::domain::{SettingId, SettingValue, UserSettings};

/// One setting, tagged by its id.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "id", rename_all = "kebab-case")]
#[ts(export)]
pub enum UserSetting {
    /// Off: every AI spot shows its labelled fallback ("AI off").
    AiAssistance {
        /// On or off.
        value: bool,
        /// None: a switch.
        choices: Vec<SettingChoice>,
    },
    /// Hours a day.
    StudyHours {
        /// One of the choices.
        value: f64,
        /// The hour counts offered.
        choices: Vec<SettingChoice>,
    },
    /// The weekdays the user studies (0 = Sunday).
    StudyDays {
        /// Sorted weekday numbers.
        value: Vec<u8>,
        /// Weekdays, Monday first.
        choices: Vec<SettingChoice>,
    },
}

/// One choice a setting offers.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct SettingChoice {
    /// An hour count or a weekday number.
    pub value: f64,
    /// "1.5 h", "Mon".
    pub label: String,
}

/// Every setting.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct UserSettingList {
    /// AI assistance, study hours, study days.
    pub items: Vec<UserSetting>,
}

/// A new value: `true`/`false`, a number, or a list of numbers, as the setting takes.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct UserSettingUpdate {
    /// The new value.
    pub value: UserSettingValue,
}

/// A setting's value as sent.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum UserSettingValue {
    /// `ai-assistance`.
    Flag(bool),
    /// `study-hours`.
    Number(f64),
    /// `study-days`.
    List(Vec<f64>),
}

impl From<UserSettingValue> for SettingValue {
    fn from(value: UserSettingValue) -> Self {
        match value {
            UserSettingValue::Flag(on) => Self::Flag(on),
            UserSettingValue::Number(number) => Self::Number(number),
            UserSettingValue::List(list) => Self::List(list),
        }
    }
}

impl UserSetting {
    /// The setting `id` of `settings`, with its choices.
    #[must_use]
    pub fn of(id: SettingId, settings: &UserSettings) -> Self {
        match id {
            SettingId::AiAssistance => Self::AiAssistance {
                value: settings.ai_assistance,
                choices: Vec::new(),
            },
            SettingId::StudyHours => Self::StudyHours {
                value: settings.study_hours.into(),
                choices: HOUR_CHOICES
                    .iter()
                    .map(|&time| SettingChoice {
                        value: time.into(),
                        label: time.to_string(),
                    })
                    .collect(),
            },
            SettingId::StudyDays => Self::StudyDays {
                value: settings.study_days.clone(),
                choices: WEEK_ORDER
                    .iter()
                    .map(|&day| SettingChoice {
                        value: day.into(),
                        label: day_label(day).to_owned(),
                    })
                    .collect(),
            },
        }
    }
}

impl From<UserSettings> for UserSettingList {
    fn from(settings: UserSettings) -> Self {
        let ids = [
            SettingId::AiAssistance,
            SettingId::StudyHours,
            SettingId::StudyDays,
        ];
        Self {
            items: ids.map(|id| UserSetting::of(id, &settings)).into(),
        }
    }
}
