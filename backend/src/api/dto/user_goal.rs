//! DTOs for `/api/v1/users/{user_id}/goals` (routes 36 and 37).

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::domain::user_goal as goal;
use crate::services::user_goal::{GoalItem, GoalList};

mod card;
mod create;

pub use card::{CarryOver, CarryPair, Distance, GoalAction, GoalFinished, HomeStackOffer};
pub use create::UserGoalCreate;

/// One goal: its Profile card, whether it is active, its latest path and whether it is finished.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserGoal {
    /// The goal.
    pub id: Uuid,
    /// Still the current goal (false once finished).
    pub is_active: bool,
    /// The latest path version; null before the path is built.
    pub path_id: Option<Uuid>,
    /// Set once every step is done.
    pub finished: Option<GoalFinished>,
    /// "Your goal · New stack".
    pub type_label: String,
    /// The goal's title.
    pub title: String,
    /// From the home stack; null without one.
    pub distance: Option<Distance>,
    /// "Path version 2".
    pub progress_label: String,
    /// "3 of 7 steps".
    pub progress_count: Option<String>,
    /// Done steps in percent.
    pub progress_percent: u8,
    /// What comes next.
    pub next_text: String,
    /// The one button; null once finished.
    pub primary: Option<GoalAction>,
    /// "Change goal" or "Choose your next goal".
    pub change_label: String,
    /// What carries over.
    pub carry_over: CarryOver,
}

impl From<GoalItem> for UserGoal {
    fn from(item: GoalItem) -> Self {
        let card = item.card;
        let carry = card.carry_over;
        Self {
            id: item.goal.id.0,
            is_active: card.finished.is_none(),
            path_id: item.path.map(|p| p.0),
            finished: card.finished.map(|f: goal::GoalFinished| GoalFinished {
                title: f.title,
                text: f.text,
                saved_in: f.saved_in,
            }),
            type_label: card.type_label,
            title: card.title,
            distance: card.distance.map(Distance::from),
            progress_label: card.progress_label,
            progress_count: card.progress_count,
            progress_percent: card.progress_percent,
            next_text: card.next_text,
            primary: card.primary.map(|a| GoalAction {
                label: a.label,
                to: a.to,
            }),
            change_label: card.change_label,
            carry_over: CarryOver {
                head_start: carry.head_start,
                items: carry
                    .items
                    .into_iter()
                    .map(|(from, to)| CarryPair { from, to })
                    .collect(),
                text: carry.text,
            },
        }
    }
}

/// The user's goals, newest first, and the home stack offer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserGoalList {
    /// The current goal, or none before the first.
    pub items: Vec<UserGoal>,
    /// Set when a finished path's stack can become the home stack.
    pub home_stack_offer: Option<HomeStackOffer>,
}

impl From<GoalList> for UserGoalList {
    fn from(list: GoalList) -> Self {
        Self {
            items: list.items.into_iter().map(UserGoal::from).collect(),
            home_stack_offer: list.home_stack_offer.map(|o| HomeStackOffer {
                stack: o.stack,
                title: o.title,
                text: o.text,
                action: o.action,
            }),
        }
    }
}
