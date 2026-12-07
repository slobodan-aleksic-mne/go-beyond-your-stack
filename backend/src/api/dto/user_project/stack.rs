//! "Stacks learned" on Profile → Experience: stack goals whose path is finished.

use serde::Serialize;
use ts_rs::TS;

use crate::api::dto::user_role::{LearningSkill, LinkedSkill, links};
use crate::domain::learned;
use crate::services::experience::Linked;

/// A stack whose learning path is finished.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LearnedStack {
    /// The stack's key.
    pub id: String,
    /// "Elixir / Phoenix".
    pub name: String,
    /// When it was finished.
    pub period: String,
    /// Its skills.
    pub skills: Vec<LinkedSkill>,
    /// Skills being learned for it.
    pub learning: Vec<LearningSkill>,
    /// Always false: a finished stack grows by choosing a new goal.
    pub can_learn: bool,
}

impl From<Linked<learned::LearnedStack>> for LearnedStack {
    fn from(Linked { item, skills }: Linked<learned::LearnedStack>) -> Self {
        Self {
            id: item.key,
            name: item.name,
            period: (item.finished_at)
                .format("Finished %-d %b %Y, %H:%M UTC")
                .to_string(),
            skills: links(skills),
            learning: Vec::new(),
            can_learn: false,
        }
    }
}
