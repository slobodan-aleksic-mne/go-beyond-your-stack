//! The path's versions as Progress lists them under "When the path changes": what each one
//! meant for the user when it was saved, and the note on the latest change.

use chrono::NaiveDate;

use crate::domain::StudyTime;
use crate::domain::user_path::{PathChangeKind, UserPath, signed_hours};

/// One row of a diff: "add", "remove" or "done".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffRow {
    /// "add", "remove" or "done".
    pub kind: &'static str,
    /// The steps it names.
    pub names: String,
    /// Why.
    pub reason: String,
    /// "+6 h"; `None` for finished work.
    pub hours: Option<String>,
}

/// One version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionDiff {
    /// "v1-v2".
    pub id: String,
    /// "v1 → v2".
    pub tab: String,
    /// "Version 1 → 2".
    pub title: String,
    /// "just now · you added Ecto on the gap page".
    pub meta: String,
    /// What it meant for the user.
    pub lines: Vec<String>,
    /// The rows.
    pub rows: Vec<DiffRow>,
}

/// "just now" for the latest change today, "today", or "7 Dec".
fn when(version: &UserPath, today: NaiveDate, latest: bool) -> String {
    match version.created_at.date_naive() {
        day if day != today => day.format("%-d %b").to_string(),
        _ if latest => "just now".into(),
        _ => "today".into(),
    }
}

/// The diff of `v`; `head_start` is the plan's, `per_week` the plan's study time a week.
fn diff_of(
    v: &UserPath,
    today: NaiveDate,
    latest: bool,
    (head_start, per_week): (u8, StudyTime),
) -> VersionDiff {
    let d = &v.diff;
    let at = when(v, today, latest);
    let (n, from) = (v.number, v.number.saturating_sub(1));
    if d.change == PathChangeKind::First {
        let steps = d.names.split(", ").count();
        let head = if head_start > 0 {
            format!("A {head_start}% head start from the skills you already have")
        } else {
            "No head start: none of your skills carry over to these steps".to_owned()
        };
        return VersionDiff {
            id: "v0-v1".into(),
            tab: "v1".into(),
            title: "Version 1".into(),
            meta: format!("{at} · built from your gap"),
            lines: vec![
                format!(
                    "{steps} steps from the skill graph · {} h at {per_week} a week",
                    d.hours
                ),
                head,
                "Finished steps stay done if the path changes later".into(),
                "Your skill levels change only when you set them".into(),
            ],
            rows: vec![DiffRow {
                kind: "add",
                names: d.names.clone(),
                reason: "Built from your gap".into(),
                hours: Some(signed_hours(d.hours)),
            }],
        };
    }
    let (kind, verb, reason) = if d.change == PathChangeKind::Add {
        (
            "add",
            "added",
            "You added it to this goal; it comes after your finished steps",
        )
    } else {
        ("remove", "removed", "You removed it from this goal")
    };
    let mut rows = vec![DiffRow {
        kind,
        names: d.names.clone(),
        reason: reason.into(),
        hours: Some(signed_hours(d.hours)),
    }];
    if !d.kept.is_empty() {
        rows.push(DiffRow {
            kind: "done",
            names: d.kept.join(", "),
            reason: "Finished work is never discarded".into(),
            hours: None,
        });
    }
    VersionDiff {
        id: format!("v{from}-v{n}"),
        tab: format!("v{from} → v{n}"),
        title: format!("Version {from} → {n}"),
        meta: format!("{at} · you {verb} {} {}", d.names, d.place),
        lines: d.lines.clone(),
        rows,
    }
}

/// Every version, oldest first.
#[must_use]
pub fn version_diffs(
    versions: &[UserPath],
    today: NaiveDate,
    plan: (u8, StudyTime),
) -> Vec<VersionDiff> {
    let last = versions.len().saturating_sub(1);
    (versions.iter().enumerate())
        .map(|(i, v)| diff_of(v, today, i == last, plan))
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::domain::user_path::PathDiff;
    use crate::domain::{UserGoalId, UserPathId};
    use chrono::{TimeZone, Utc};

    /// Version `number` with `change` of `names`, saved on `day` of December 2026.
    pub(crate) fn version(number: u32, change: PathChangeKind, names: &str, day: u32) -> UserPath {
        UserPath {
            id: UserPathId::new(),
            goal: UserGoalId::new(),
            number,
            diff: PathDiff {
                change,
                names: names.into(),
                hours: 8,
                kept: if number > 1 {
                    vec!["a".into()]
                } else {
                    Vec::new()
                },
                lines: vec!["A line".into()],
                place: "on the gap page".into(),
            },
            is_change_seen: false,
            created_at: Utc.with_ymd_and_hms(2026, 12, day, 9, 0, 0).unwrap(),
        }
    }

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 7).unwrap()
    }

    #[test]
    fn version_one_says_what_the_path_was_built_from() {
        let v1 = version(1, PathChangeKind::First, "a, b", 6);
        let d = &version_diffs(
            std::slice::from_ref(&v1),
            today(),
            (40, StudyTime::from_minutes(450)),
        )[0];
        assert_eq!((d.id.as_str(), d.tab.as_str()), ("v0-v1", "v1"));
        assert_eq!(d.meta, "6 Dec · built from your gap");
        assert_eq!(
            d.lines[0],
            "2 steps from the skill graph · 8 h at 7.5 h a week"
        );
        assert!(d.lines[1].starts_with("A 40% head start"));
        let none = &version_diffs(&[v1], today(), (0, StudyTime::from_minutes(450)))[0];
        assert!(none.lines[1].starts_with("No head start"));
    }

    #[test]
    fn later_versions_say_what_changed_and_keep_finished_work() {
        let all = [
            version(1, PathChangeKind::First, "a", 7),
            version(2, PathChangeKind::Add, "x", 7),
            version(3, PathChangeKind::Remove, "y", 7),
        ];
        let diffs = version_diffs(&all, today(), (0, StudyTime::from_minutes(450)));
        assert_eq!(diffs[0].meta, "today · built from your gap");
        assert_eq!(diffs[1].meta, "today · you added x on the gap page");
        assert_eq!(
            (diffs[1].rows[0].kind, diffs[1].rows[1].kind),
            ("add", "done")
        );
        assert_eq!(diffs[2].tab, "v2 → v3");
        assert_eq!(diffs[2].meta, "just now · you removed y on the gap page");
        assert_eq!(diffs[2].lines, ["A line"]);
        let mut bare = all[2].clone();
        bare.diff.kept.clear();
        assert_eq!(
            version_diffs(&[bare], today(), (0, StudyTime::from_minutes(450)))[0]
                .rows
                .len(),
            1
        );
    }
}
