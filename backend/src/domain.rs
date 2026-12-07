//! Pure rules and types. Imports nothing outside itself (see `tests/architecture.rs`).

pub mod demo;
pub mod graph;
pub mod ids;
pub mod paging;
pub mod skill;
pub mod stack_tier;
pub mod user;
pub mod user_setting;
pub mod user_skill;
pub mod validation;

pub use ids::{SkillId, UserId};
pub use paging::{Page, PageRequest};
pub use skill::{RelationKind, SkillKind};
pub use stack_tier::StackDistance;
pub use user::{User, UserFact};
pub use user_setting::{SettingId, SettingValue, UserSettings};
pub use user_skill::{SkillSort, UserSkill, UserSkillInput};
pub use validation::FieldErrors;
