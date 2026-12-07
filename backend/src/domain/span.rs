//! The years a role or project ran: how they read ("2019–2021"), how many years they give a
//! skill, and the checks on them (real years, in order, inside the role's years).

use crate::domain::FieldErrors;

/// The first year a role may start in.
pub const FIRST_YEAR: u16 = 1970;

/// From a year to a year, or to now when `end` is `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// The first year.
    pub start: u16,
    /// The last year; `None` while it is current.
    pub end: Option<u16>,
}

impl Span {
    /// "2021–Present", "2021" (one year) or "2019–2021".
    #[must_use]
    pub fn period(&self) -> String {
        match self.end {
            None => format!("{}–Present", self.start),
            Some(end) if end == self.start => end.to_string(),
            Some(end) => format!("{}–{end}", self.start),
        }
    }

    /// Still running.
    #[must_use]
    pub fn is_current(&self) -> bool {
        self.end.is_none()
    }

    /// The last year, `this_year` while current.
    #[must_use]
    pub fn last_year(&self, this_year: u16) -> u16 {
        self.end.unwrap_or(this_year)
    }

    /// The years it gives a skill: 2021 to 2026 is 5, anything inside one year is 1 (at most 60).
    #[must_use]
    pub fn years(&self, this_year: u16) -> u8 {
        let years = self.last_year(this_year).saturating_sub(self.start).max(1);
        u8::try_from(years.min(60)).unwrap_or(60)
    }

    /// Records a message under `<at>startYear` or `<at>endYear` unless the years are real
    /// (from 1970, or the role's start, to this year, or the role's end) and in order.
    pub fn check(&self, errors: &mut FieldErrors, at: &str, within: Option<&Span>, this_year: u16) {
        let low = within.map_or(FIRST_YEAR, |role| role.start);
        let high = within.and_then(|role| role.end).unwrap_or(this_year);
        let in_role = if within.is_some() {
            " (the role's years)"
        } else {
            ""
        };
        if !(low..=high).contains(&self.start) {
            let message = format!("Enter a year from {low} to {high}{in_role}.");
            errors.add(&format!("{at}startYear"), message);
            return;
        }
        match self.end {
            None if within.is_some_and(|role| role.end.is_some()) => {
                let message = format!("The role ended in {high}; enter a year up to {high}.");
                errors.add(&format!("{at}endYear"), message);
            }
            Some(end) if !(self.start..=high).contains(&end) => {
                let message = format!("Enter a year from {} to {high}{in_role}.", self.start);
                errors.add(&format!("{at}endYear"), message);
            }
            _ => {}
        }
    }
}

/// The years these spans cover together, overlaps counted once: 2019–2021 and 2021–now (2026)
/// make 7, not 2 + 5. Each separate stretch counts at least 1. At most 60.
#[must_use]
pub fn covered_years(spans: &[Span], this_year: u16) -> u8 {
    let mut stretches: Vec<(u16, u16)> = spans
        .iter()
        .map(|span| (span.start, span.last_year(this_year)))
        .collect();
    stretches.sort_unstable();
    let mut total: u16 = 0;
    let mut current: Option<(u16, u16)> = None;
    for (from, to) in stretches {
        match current.as_mut() {
            Some(open) if from <= open.1 => open.1 = open.1.max(to),
            _ => {
                total += current.map_or(0, |(a, b)| b.saturating_sub(a).max(1));
                current = Some((from, to));
            }
        }
    }
    total += current.map_or(0, |(a, b)| b.saturating_sub(a).max(1));
    u8::try_from(total.min(60)).unwrap_or(60)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u16 = 2026;

    fn span(start: u16, end: Option<u16>) -> Span {
        Span { start, end }
    }

    #[test]
    fn periods_read_like_a_cv() {
        assert_eq!(span(2021, None).period(), "2021–Present");
        assert_eq!(span(2021, Some(2021)).period(), "2021");
        assert_eq!(span(2019, Some(2021)).period(), "2019–2021");
        assert!(span(2021, None).is_current());
        assert!(!span(2021, Some(2022)).is_current());
    }

    #[test]
    fn a_span_gives_at_least_one_year_and_at_most_sixty() {
        assert_eq!(span(2021, None).years(NOW), 5);
        assert_eq!(span(2024, Some(2024)).years(NOW), 1);
        assert_eq!(span(1950, None).years(NOW), 60);
        assert_eq!(
            span(2030, None).years(NOW),
            1,
            "a start after now still gives 1"
        );
    }

    #[test]
    fn overlapping_spans_count_once() {
        let spans = [span(2021, None), span(2019, Some(2021))];
        assert_eq!(covered_years(&spans, NOW), 7);
        let apart = [
            span(2010, Some(2012)),
            span(2015, Some(2015)),
            span(2011, Some(2012)),
        ];
        assert_eq!(covered_years(&apart, NOW), 3, "2010–2012 is 2, 2015 is 1");
        assert_eq!(covered_years(&[], NOW), 0);
        assert_eq!(covered_years(&[span(1900, None)], NOW), 60);
    }

    fn errors_of(value: Span, within: Option<&Span>) -> Vec<(String, String)> {
        let mut errors = FieldErrors::default();
        value.check(&mut errors, "p.", within, NOW);
        errors.into_map().into_iter().collect()
    }

    #[test]
    fn years_must_be_real_and_in_order() {
        assert_eq!(errors_of(span(1970, Some(2026)), None), []);
        assert_eq!(errors_of(span(2026, None), None), []);
        let early = errors_of(span(1969, None), None);
        assert_eq!(early[0].0, "p.startYear");
        assert_eq!(early[0].1, "Enter a year from 1970 to 2026.");
        assert_eq!(errors_of(span(2027, None), None)[0].0, "p.startYear");
        let backwards = errors_of(span(2020, Some(2019)), None);
        assert_eq!(backwards[0].1, "Enter a year from 2020 to 2026.");
        assert_eq!(errors_of(span(2020, Some(2027)), None)[0].0, "p.endYear");
    }

    #[test]
    fn a_project_stays_inside_its_role() {
        let role = span(2019, Some(2021));
        assert_eq!(errors_of(span(2019, Some(2021)), Some(&role)), []);
        let before = errors_of(span(2018, Some(2020)), Some(&role));
        assert_eq!(
            before[0].1,
            "Enter a year from 2019 to 2021 (the role's years)."
        );
        let ongoing = errors_of(span(2020, None), Some(&role));
        assert_eq!(
            ongoing[0].1,
            "The role ended in 2021; enter a year up to 2021."
        );
        let after = errors_of(span(2020, Some(2022)), Some(&role));
        assert_eq!(
            after[0].1,
            "Enter a year from 2020 to 2021 (the role's years)."
        );
        let current = span(2021, None);
        assert_eq!(errors_of(span(2022, None), Some(&current)), []);
    }
}
