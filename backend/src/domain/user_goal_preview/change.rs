//! The switch as chips: what stays done, what starts, what is put aside, and the time ahead.

use super::{PreviewSide, shorts};
use crate::domain::user_gap_preview::PathChange;
use crate::domain::user_goal::weeks_text;
use crate::domain::user_path::hours_of;

/// The change of switching from `current` to `target`.
pub fn switch_change(
    current: Option<PreviewSide<'_>>,
    target: PreviewSide<'_>,
    per_week: f32,
) -> PathChange {
    let built = current.filter(|c| c.version > 0);
    let ahead = target.steps.get(target.done..).unwrap_or_default();
    let hours = hours_of(ahead);
    let mut kept = built.map_or_else(Vec::new, |c| shorts(&c.steps[..c.done]));
    kept.extend(shorts(&target.steps[..target.done]));
    let steps = ahead.len();
    PathChange {
        title: "Approve the new goal?".into(),
        reason: if target.version > 0 {
            format!(
                "Your path for “{}” comes back where you left it; your current path is saved.",
                target.title
            )
        } else {
            format!(
                "A new path starts for “{}”. Your current path is saved and comes back if you switch back.",
                target.title
            )
        },
        version: format!(
            "{} → {}",
            current.map_or("No path", |c| c.title),
            target.title
        ),
        kept,
        added: shorts(ahead),
        removed: built.map_or_else(Vec::new, |c| shorts(&c.steps[c.done..])),
        hours_delta: Some(format!("{hours} h on the new path")),
        next: ahead.first().map(|s| s.name.clone()),
        ahead: format!(
            "{steps} {} · {hours} h, {}",
            if steps == 1 { "step" } else { "steps" },
            weeks_text(hours, per_week)
        ),
    }
}
