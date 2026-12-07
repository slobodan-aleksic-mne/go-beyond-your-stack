//! The level dialog after a skill step, and the levels set on the path: completion is not
//! mastery, so the level is the user's to set.

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::domain::path_progress_report::{LevelChange as Change, LevelCheck as Check};

/// One level button.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LevelOption {
    /// 1–5.
    pub level: u8,
    /// "Keep level 1" or "Set Ecto to level 3".
    pub action: String,
}

/// The AI level quiz: offered, or why not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LevelQuiz {
    /// Offered.
    pub available: bool,
    /// The offer, or why the user picks the level instead.
    pub text: String,
}

/// The level dialog (`LevelCheck` in the client).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LevelCheck {
    /// The skill.
    pub skill_id: Uuid,
    /// Its short name.
    pub name: String,
    /// The user's level now.
    pub current_level: u8,
    /// The step's target.
    pub target_level: u8,
    /// "Was 1 · step target 3".
    pub note: String,
    /// Levels 1–5.
    pub options: Vec<LevelOption>,
    /// The quiz.
    pub quiz: LevelQuiz,
}

impl From<Check> for LevelCheck {
    fn from(c: Check) -> Self {
        Self {
            note: c.note(),
            options: (c.options().into_iter())
                .map(|(level, action)| LevelOption { level, action })
                .collect(),
            skill_id: c.skill_id.0,
            name: c.name,
            current_level: c.current,
            target_level: c.target,
            quiz: LevelQuiz {
                available: c.quiz,
                text: c.quiz_text,
            },
        }
    }
}

/// A level set for a skill this path taught.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct LevelChange {
    /// The skill's short name.
    pub name: String,
    /// "Lv 1 → 3".
    pub change: String,
    /// "on this path".
    pub when: String,
}

impl From<Change> for LevelChange {
    fn from(c: Change) -> Self {
        Self {
            name: c.name,
            change: c.change,
            when: c.when,
        }
    }
}
