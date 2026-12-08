//! The goal card on Profile, and what is offered around a goal.

pub mod card;
pub mod carry;
pub mod facts;
pub mod finished;
pub mod offer;

pub use card::{CardAction, GoalCard, goal_card};
pub use carry::{CarryOver, carry_over};
pub use facts::CardFacts;
pub use finished::GoalFinished;
pub use offer::{HomeStackOffer, PROJECT_EXAMPLES};
