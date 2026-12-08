//! The Gap page: the missing skills as cards per tier with a learn-first order, the quest header,
//! the skill tree, and a project's suggestions.

use crate::domain::StackDistance;

pub mod build;
pub mod card;
pub mod review;
pub mod view;

pub use build::{GapFacts, gap_view};
pub use card::GapCard;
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
