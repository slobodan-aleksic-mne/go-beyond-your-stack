//! Years of experience as a form sends them while the user types: blank, a fraction or far too
//! many. They reach the service as a value it refuses, so the answer is the field's own 422
//! message instead of a JSON error.

use serde::{Deserialize, Deserializer};

use crate::domain::validation::YEARS;

/// What stands for years that are none: over the limit, so validation refuses it.
const INVALID: u8 = u8::MAX;

/// The whole years in `sent`, or `INVALID`.
fn whole(sent: Option<f64>) -> u8 {
    let is = |years: &u8| sent.is_some_and(|s| (f64::from(*years) - s).abs() < f64::EPSILON);
    YEARS.clone().find(is).unwrap_or(INVALID)
}

/// Required years.
pub fn required<'de, D: Deserializer<'de>>(d: D) -> Result<u8, D::Error> {
    Option::<f64>::deserialize(d).map(whole)
}

/// Optional years: `null` or absent keeps the stored ones.
pub fn optional<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u8>, D::Error> {
    let sent = Option::<f64>::deserialize(d)?;
    Ok(sent.map(|years| whole(Some(years))))
}
