//! The switch as chips: what stays done, what starts, what is put aside, and the time ahead. A
//! skill on both paths (the same stack for another goal) is named once or not at all.

use super::{PreviewSide, shorts};
use crate::domain::stack_plan::steps::Step;
use crate::domain::user_gap_preview::PathChange;
use crate::domain::user_goal::weeks_text;
use crate::domain::user_path::hours_of;

/// The short names of `steps` that are not among `others`.
fn only(steps: &[Step], others: &[Step]) -> Vec<String> {
    let is_new = |s: &&Step| others.iter().all(|o| o.skill_id != s.skill_id);
    steps
        .iter()
        .filter(is_new)
        .map(|s| s.short.clone())
        .collect()
}

/// The change of switching from `current` to `target`.
pub fn switch_change(
    current: Option<PreviewSide<'_>>,
    target: PreviewSide<'_>,
    per_week: f32,
) -> PathChange {
    let built = current.filter(|c| c.version > 0);
    let ahead = target.steps.get(target.done..).unwrap_or_default();
    let hours = hours_of(ahead);
    let (was_done, was_ahead) = built.map_or((&[][..], &[][..]), |c| c.steps.split_at(c.done));
    let mut kept = shorts(was_done);
    kept.extend(only(&target.steps[..target.done], was_done));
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
        added: only(ahead, was_ahead),
        removed: only(was_ahead, ahead),
        hours_delta: Some(format!("{hours} h on the new path")),
        next: ahead.first().map(|s| s.name.clone()),
        ahead: format!(
            "{steps} {} · {hours} h, {}",
            if steps == 1 { "step" } else { "steps" },
            weeks_text(hours, per_week)
        ),
    }
}
