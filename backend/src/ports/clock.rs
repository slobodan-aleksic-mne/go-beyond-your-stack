//! The current time, behind a port so tests can fix it.

/// What a use case may ask about the date.
pub trait Clock: Send + Sync + std::fmt::Debug {
    /// The current calendar year.
    fn this_year(&self) -> u16;

    /// Today's date.
    fn today(&self) -> chrono::NaiveDate;
}
