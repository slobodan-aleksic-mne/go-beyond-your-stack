//! The rules of a goal's gap: which skills are missing, which can be added, and when the gap can be
//! changed.

mod addable;
pub mod edit;
pub mod missing;

pub use addable::addable;
pub use edit::{GapEditError, GapState};
pub use missing::{MissingSkill, Origins, missing};

/// What an edit does to the gap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GapMove {
    /// A skill joins.
    Add,
    /// A skill leaves.
    Remove,
}
