//! `StudyTime`: study time in whole minutes, so sums and comparisons are exact. Texts and the API
//! show it in hours, one decimal at most.

use std::fmt;
use std::iter::Sum;
use std::ops::{Add, Mul};

/// An amount of study time.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StudyTime(u32);

impl StudyTime {
    /// No time.
    pub const ZERO: Self = Self(0);
    /// The shortest week a plan is counted with.
    pub const HALF_HOUR: Self = Self(30);

    /// `minutes` minutes.
    #[must_use]
    pub const fn from_minutes(minutes: u32) -> Self {
        Self(minutes)
    }

    /// `hours` whole hours.
    #[must_use]
    pub const fn from_hours(hours: u32) -> Self {
        Self(hours.saturating_mul(60))
    }

    /// In minutes.
    #[must_use]
    pub const fn minutes(self) -> u32 {
        self.0
    }

    /// What is left after taking `other` away; never below zero.
    #[must_use]
    pub const fn minus(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }

    /// The share `part` of `whole`, to the minute; all of it for `part` past the end, nothing
    /// for an empty whole.
    #[must_use]
    pub fn share(self, part: usize, whole: usize) -> Self {
        let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
        let minutes = (u64::from(self.0).saturating_mul(count(part.min(whole))))
            .checked_div(count(whole))
            .unwrap_or(0);
        Self(u32::try_from(minutes).unwrap_or(self.0))
    }

    /// How many whole times `other` fits in; 0 when `other` is no time.
    #[must_use]
    pub fn whole_times(self, other: Self) -> u32 {
        self.0.checked_div(other.0).unwrap_or(0)
    }

    /// The weeks it takes at `per_week` (counted as at least half an hour), rounded up.
    #[must_use]
    pub fn weeks(self, per_week: Self) -> u32 {
        self.0.div_ceil(per_week.max(Self::HALF_HOUR).0)
    }

    /// Tenths of an hour, rounded.
    fn tenths(self) -> u32 {
        self.0.saturating_add(3) / 6
    }

    /// Hours without the unit: "7.5", "2".
    #[must_use]
    pub fn number(self) -> String {
        match (self.tenths() / 10, self.tenths() % 10) {
            (hours, 0) => hours.to_string(),
            (hours, tenth) => format!("{hours}.{tenth}"),
        }
    }
}

/// "7.5 h": one decimal at most.
impl fmt::Display for StudyTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} h", self.number())
    }
}

/// Hours as the API sends them: 7.5, one decimal at most.
impl From<StudyTime> for f64 {
    fn from(time: StudyTime) -> Self {
        Self::from(time.tenths()) / 10.0
    }
}

impl Add for StudyTime {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
}

impl Mul<u32> for StudyTime {
    type Output = Self;

    fn mul(self, times: u32) -> Self {
        Self(self.0.saturating_mul(times))
    }
}

impl Sum for StudyTime {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, Add::add)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn min(minutes: u32) -> StudyTime {
        StudyTime::from_minutes(minutes)
    }

    #[test]
    fn it_reads_in_hours_with_one_decimal_at_most() {
        let texts = [0, 30, 120, 400, 450].map(|m| min(m).to_string());
        assert_eq!(texts, ["0 h", "0.5 h", "2 h", "6.7 h", "7.5 h"]);
        assert!((f64::from(min(450)) - 7.5).abs() < f64::EPSILON);
    }

    #[test]
    fn sums_are_exact_and_never_go_below_zero() {
        let week: StudyTime = [min(90); 5].into_iter().sum();
        assert_eq!((week, week), (min(90) * 5, min(450)));
        assert_eq!(min(30).minus(min(90)), StudyTime::ZERO);
        assert_eq!(min(90).minus(min(30)).minutes(), 60);
    }

    #[test]
    fn a_share_is_to_the_minute() {
        let ten = StudyTime::from_hours(10);
        assert_eq!(ten.share(1, 3), min(200));
        assert_eq!(ten.share(5, 3), ten, "never more than all of it");
        assert_eq!(ten.share(0, 0), StudyTime::ZERO);
    }

    #[test]
    fn weeks_round_up_and_days_round_down() {
        let per_week = min(450);
        assert_eq!(StudyTime::from_hours(15).weeks(per_week), 2, "exactly two");
        assert_eq!(StudyTime::from_hours(16).weeks(per_week), 3);
        assert_eq!(
            StudyTime::from_hours(2).weeks(StudyTime::ZERO),
            4,
            "no study time counts as half an hour"
        );
        assert_eq!(min(200).whole_times(min(90)), 2);
        assert_eq!(min(200).whole_times(StudyTime::ZERO), 0);
    }
}
