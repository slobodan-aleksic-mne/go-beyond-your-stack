//! One way to say "how much of it": whole percent, rounded.

/// `part` of `whole` in percent: rounded, at most 100, and 0 for an empty whole.
#[must_use]
pub fn percent(part: impl TryInto<u64>, whole: impl TryInto<u64>) -> u8 {
    let part = part.try_into().unwrap_or(u64::MAX);
    let whole = whole.try_into().unwrap_or(u64::MAX);
    let share = (part.saturating_mul(100).saturating_add(whole / 2)).checked_div(whole);
    u8::try_from(share.unwrap_or(0).min(100)).unwrap_or(100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_rounds_and_stays_between_0_and_100() {
        assert_eq!((percent(1_u32, 3_u32), percent(2_u32, 3_u32)), (33, 67));
        assert_eq!((percent(1_usize, 8_usize), percent(3_u8, 2_u8)), (13, 100));
        assert_eq!(percent(0_u32, 0_u32), 0);
    }
}
