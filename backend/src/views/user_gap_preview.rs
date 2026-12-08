//! What a gap edit would do to a built path, shown before the user approves it: what stays
//! done, what joins and leaves, the hours and what comes next. Nothing is written.

use std::collections::HashSet;

use crate::domain::StudyTime;
use crate::domain::stack_plan::Trail;
use crate::domain::user_gap_item::GapMove;
use crate::domain::user_path::{hours_of, signed_hours, weeks_text};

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

/// The change from `before` to `after` at version `version`.
#[must_use]
pub fn path_change(
    before: &Trail,
    after: &Trail,
    version: u32,
    (change, name): (GapMove, &str),
    per_week: StudyTime,
) -> PathChange {
    let had: HashSet<&str> = before.all().iter().map(|s| s.id.as_str()).collect();
    let has: HashSet<&str> = after.all().iter().map(|s| s.id.as_str()).collect();
    let hours = i64::from(hours_of(after.all())) - i64::from(hours_of(before.all()));
    let rest = after.ahead();
    let left_hours = hours_of(rest);
    let steps = if rest.len() == 1 { "step" } else { "steps" };
    PathChange {
        title: format!("Approve path version {}?", version + 1),
        reason: format!(
            "You {} {name} on the gap page; nothing changes until you approve.",
            match change {
                GapMove::Add => "add",
                GapMove::Remove => "remove",
            }
        ),
        version: format!("v{version} → v{}", version + 1),
        kept: (after.finished().iter()).map(|s| s.short.clone()).collect(),
        added: (after.all().iter())
            .filter(|s| !had.contains(s.id.as_str()))
            .map(|s| s.short.clone())
            .collect(),
        removed: (before.all().iter())
            .filter(|s| !has.contains(s.id.as_str()))
            .map(|s| s.short.clone())
            .collect(),
        hours_delta: (hours != 0).then(|| signed_hours(i32::try_from(hours).unwrap_or(0))),
        next: rest.first().map(|s| s.name.clone()),
        ahead: if after.is_complete() {
            "This finishes your goal".to_owned()
        } else {
            let weeks = weeks_text(StudyTime::from_hours(left_hours), per_week);
            format!("{} {steps} left · {left_hours} h, {weeks}", rest.len())
        },
    }
}
