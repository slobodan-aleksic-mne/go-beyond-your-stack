//! What a gap edit would do to a built path, shown before the user approves it: what stays
//! done, what joins and leaves, the hours and what comes next. Nothing is written.

use std::collections::HashSet;

use crate::domain::stack_plan::steps::Step;
use crate::domain::user_goal::weeks_text;
use crate::domain::user_path::{hours_of, signed_hours};

/// The change, as the approval dialog shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathChange {
    /// "Approve path version 3?".
    pub title: String,
    /// What the user did.
    pub reason: String,
    /// "v2 → v3".
    pub version: String,
    /// Finished steps: they stay done.
    pub kept: Vec<String>,
    /// Steps that join.
    pub added: Vec<String>,
    /// Steps that leave.
    pub removed: Vec<String>,
    /// "+12 h"; `None` when the time does not change.
    pub hours_delta: Option<String>,
    /// The next step's name.
    pub next: Option<String>,
    /// "3 steps left · 21 h, about 3 weeks".
    pub ahead: String,
}

/// The change from `before` to `after` at version `version` with `done` steps finished.
#[must_use]
pub fn path_change(
    before: &[Step],
    after: &[Step],
    done: usize,
    version: u32,
    (add, name): (bool, &str),
    per_week: f32,
) -> PathChange {
    let had: HashSet<&str> = before.iter().map(|s| s.id.as_str()).collect();
    let has: HashSet<&str> = after.iter().map(|s| s.id.as_str()).collect();
    let hours = i64::from(hours_of(after)) - i64::from(hours_of(before));
    let rest = after.get(done..).unwrap_or_default();
    let left_hours = hours_of(rest);
    let steps = if rest.len() == 1 { "step" } else { "steps" };
    PathChange {
        title: format!("Approve path version {}?", version + 1),
        reason: format!(
            "You {} {name} on the gap page; nothing changes until you approve.",
            if add { "add" } else { "remove" }
        ),
        version: format!("v{version} → v{}", version + 1),
        kept: before.iter().take(done).map(|s| s.short.clone()).collect(),
        added: after
            .iter()
            .filter(|s| !had.contains(s.id.as_str()))
            .map(|s| s.short.clone())
            .collect(),
        removed: before
            .iter()
            .filter(|s| !has.contains(s.id.as_str()))
            .map(|s| s.short.clone())
            .collect(),
        hours_delta: (hours != 0).then(|| signed_hours(i32::try_from(hours).unwrap_or(0))),
        next: rest.first().map(|s| s.name.clone()),
        ahead: format!(
            "{} {steps} left · {left_hours} h, {}",
            rest.len(),
            weeks_text(left_hours, per_week)
        ),
    }
}
