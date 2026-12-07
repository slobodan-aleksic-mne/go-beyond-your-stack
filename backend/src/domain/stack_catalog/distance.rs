//! How far a goal is from a home stack: `STACK_TIERS.md` rows, measured from the root language.

use super::StackCatalog;
use crate::domain::{SkillId, StackDistance};

impl StackCatalog {
    /// A row's language skill.
    pub(super) fn row_language(&self, row: &str) -> Option<&SkillId> {
        self.rows
            .iter()
            .find(|r| r.name == row)
            .map(|r| &r.language)
    }

    /// The rows `row` lists at `distance`, in `STACK_TIERS.md` order ("—" for none).
    #[must_use]
    pub fn tier_text(&self, row: &str, distance: StackDistance) -> String {
        let names: Vec<&str> = self
            .rows
            .iter()
            .filter(|to| self.distances.get(&(row.to_owned(), to.name.clone())) == Some(&distance))
            .map(|to| to.name.as_str())
            .collect();
        if names.is_empty() {
            "—".to_owned()
        } else {
            names.join(", ")
        }
    }

    /// The tiers row a goal is measured to: the row whose language its plan starts with.
    #[must_use]
    pub fn goal_row(&self, key: &str) -> Option<&str> {
        let first = self.plans.get(key)?.skills.first()?.skill_id;
        let row = self.rows.iter().find(|r| r.language == first);
        row.map(|r| r.name.as_str())
    }

    /// How far goal `key` is from home row `from`; `None` when `from` lists no distances.
    #[must_use]
    pub fn distance(&self, from: &str, key: &str) -> Option<StackDistance> {
        let target = self.goal_row(key)?;
        if !self.distances.keys().any(|(f, _)| f == from) {
            return None;
        }
        // TypeScript and JavaScript (Node.js) are one family: close to each other.
        let node = |row: &str| row.contains("Node.js");
        if node(from) && node(target) {
            return Some(StackDistance::Close);
        }
        let found = self
            .distances
            .iter()
            .find(|((f, to), _)| f == from && (to == target || (node(target) && node(to))));
        Some(found.map_or(StackDistance::Far, |(_, d)| *d))
    }
}
