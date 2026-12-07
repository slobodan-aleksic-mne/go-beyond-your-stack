//! The parts of the goal card DTO: distance, carry-over, the button, the finished goal and the
//! home stack offer.

use serde::Serialize;
use ts_rs::TS;

use crate::domain::StackDistance;

/// How far a goal is from the home stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Distance {
    /// Similar model and tooling.
    Close,
    /// A new type system or runtime model.
    Medium,
    /// A new paradigm.
    Far,
}

impl From<StackDistance> for Distance {
    fn from(d: StackDistance) -> Self {
        match d {
            StackDistance::Close => Self::Close,
            StackDistance::Medium => Self::Medium,
            StackDistance::Far => Self::Far,
        }
    }
}

/// One "from → to" pair.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CarryPair {
    /// What the user knows ("Django ORM").
    pub from: String,
    /// What it maps to ("Ecto").
    pub to: String,
}

/// What the user's skills cover.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CarryOver {
    /// "38% head start".
    pub head_start: Option<String>,
    /// Up to three pairs.
    pub items: Vec<CarryPair>,
    /// The sentence shown instead of pairs.
    pub text: Option<String>,
}

/// The card's button.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct GoalAction {
    /// "Continue my path".
    pub label: String,
    /// The client route.
    pub to: String,
}

/// Where a finished goal was saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GoalFinished {
    /// "Rust / Axum is complete".
    pub title: String,
    /// Steps, hours and XP.
    pub text: String,
    /// "Saved under Profile → Experience → Stacks learned.".
    pub saved_in: String,
}

/// The offer to make a finished stack the home stack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct HomeStackOffer {
    /// The home stack it sets.
    pub stack: String,
    /// The heading.
    pub title: String,
    /// Why.
    pub text: String,
    /// The button.
    pub action: String,
}

impl From<crate::domain::user_goal::HomeStackOffer> for HomeStackOffer {
    fn from(o: crate::domain::user_goal::HomeStackOffer) -> Self {
        Self {
            stack: o.stack,
            title: o.title,
            text: o.text,
            action: o.action,
        }
    }
}
