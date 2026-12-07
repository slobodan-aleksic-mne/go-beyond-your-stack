//! Pure rules and types. Imports nothing outside itself (see `tests/architecture.rs`).

pub mod graph;
pub mod ids;
pub mod paging;
pub mod skill;
pub mod stack_tier;
pub mod validation;

pub use ids::{SkillId, UserId};
pub use paging::{Page, PageRequest};
pub use skill::{RelationKind, SkillKind};
pub use stack_tier::StackDistance;
pub use validation::FieldErrors;
