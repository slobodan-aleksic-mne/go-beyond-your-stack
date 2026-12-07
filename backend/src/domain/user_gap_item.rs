//! The gap of a goal: the plan's skills the user still has to learn, as cards per tier with a
//! learn-first order, the quest header and the skill tree, and the skills that can be added.

use crate::domain::StackDistance;

mod addable;
pub mod build;
pub mod card;
pub mod edit;
pub mod missing;
pub mod review;
pub mod view;

pub use addable::addable;
pub use build::{GapFacts, gap_view};
pub use card::GapCard;
pub use edit::{GapEditError, GapState};
pub use missing::{MissingSkill, Origins, missing};
pub use review::{GapReview, gap_review};
pub use view::{GapGroup, GapPriority, GapView, Quest, Tone};

/// "Far · hard quest".
#[must_use]
pub fn tier_label(distance: StackDistance) -> &'static str {
    match distance {
        StackDistance::Close => "Close · quick quest",
        StackDistance::Medium => "Medium · steady quest",
        StackDistance::Far => "Far · hard quest",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_distance_has_a_quest_label() {
        let labels = StackDistance::ALL.map(tier_label);
        assert_eq!(
            labels,
            [
                "Close · quick quest",
                "Medium · steady quest",
                "Far · hard quest"
            ]
        );
    }
}
