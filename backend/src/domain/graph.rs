//! The skill graph as the app uses it: the rows of `seed/skills.json` (read-only) combined with
//! `seed/skill_kinds.json`, which names each skill's kind and the parent links the file has
//! backwards.

pub mod category;
pub mod check;
pub mod combine;
pub mod kinds;
mod learn;
pub mod lookup;
pub mod quick_add;
pub mod search;

pub use category::Category;
pub use check::GraphError;
pub use combine::{Graph, GraphRelation, GraphSkill, combine};
pub use kinds::{GraphRow, SkillKinds};
pub use lookup::{GraphNode, SkillGraph};
pub use search::{SearchScope, SkillOption, SkillRef, search};
