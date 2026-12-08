//! The note on the latest path change: shown once until it is seen, then kept under "When
//! the path changes".

use super::Stats;
use super::versions::VersionDiff;
use crate::domain::user_path::{PathChangeKind, UserPath, signed_hours};
use crate::views::user_gap_preview::PathChange;

/// The note on the change that made the latest version; `None` while it is version 1.
#[must_use]
pub fn path_change(
    latest: &UserPath,
    diff: &VersionDiff,
    next: Option<String>,
    stats: &Stats,
) -> Option<PathChange> {
    let d = &latest.diff;
    let names = || d.names.split(", ").map(str::to_owned).collect::<Vec<_>>();
    let left = stats.steps_total - stats.steps_done;
    (d.change != PathChangeKind::First).then(|| PathChange {
        title: "Your learning path changed".into(),
        reason: diff.meta.clone(),
        version: diff.tab.clone(),
        kept: d.kept.clone(),
        added: if d.change == PathChangeKind::Add {
            names()
        } else {
            Vec::new()
        },
        removed: if d.change == PathChangeKind::Remove {
            names()
        } else {
            Vec::new()
        },
        hours_delta: (d.hours != 0).then(|| signed_hours(d.hours)),
        next,
        ahead: format!(
            "{left} {} left · {} done",
            if left == 1 { "step" } else { "steps" },
            stats.hours_text
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::StudyTime;
    use crate::views::path_progress_report::version_diffs;
    use crate::views::path_progress_report::versions::tests::version;

    fn stats(done: usize) -> Stats {
        Stats {
            steps_done: done,
            steps_total: 5,
            hours_text: "16 of 32 h".into(),
            xp_earned: 0,
            xp_total: 0,
        }
    }

    fn change(v: &UserPath, done: usize) -> Option<PathChange> {
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        let diff = &version_diffs(
            std::slice::from_ref(v),
            today,
            (0, StudyTime::from_minutes(450)),
        )[0];
        path_change(v, diff, Some("b".into()), &stats(done))
    }

    #[test]
    fn version_one_is_no_change() {
        assert_eq!(change(&version(1, PathChangeKind::First, "a", 7), 0), None);
    }

    #[test]
    fn the_note_names_what_joined_or_left_and_what_is_ahead() {
        let add = change(&version(2, PathChangeKind::Add, "x, y", 7), 2).unwrap();
        assert_eq!((add.added.len(), add.removed.len()), (2, 0));
        assert_eq!(add.hours_delta.as_deref(), Some("+8 h"));
        assert_eq!(add.ahead, "3 steps left · 16 of 32 h done");
        assert_eq!(
            (add.kept, add.next),
            (vec!["a".to_owned()], Some("b".into()))
        );
        let mut v = version(3, PathChangeKind::Remove, "y", 7);
        v.diff.hours = 0;
        let remove = change(&v, 4).unwrap();
        assert_eq!(
            (remove.added.len(), remove.removed),
            (0, vec!["y".to_owned()])
        );
        assert_eq!(remove.hours_delta, None);
        assert_eq!(remove.ahead, "1 step left · 16 of 32 h done");
    }
}
