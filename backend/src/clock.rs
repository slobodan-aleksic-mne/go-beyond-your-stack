//! The clock adapter: the system's date.

use chrono::Datelike;

use crate::ports::Clock;

/// The real clock (UTC).
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn this_year(&self) -> u16 {
        u16::try_from(chrono::Utc::now().year()).unwrap_or(u16::MAX)
    }

    fn today(&self) -> chrono::NaiveDate {
        chrono::Utc::now().date_naive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_year_is_a_real_one() {
        assert!(SystemClock.this_year() >= 2026);
        assert_eq!(
            i32::from(SystemClock.this_year()),
            SystemClock.today().year()
        );
    }
}
