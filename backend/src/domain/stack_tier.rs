//! Home stack tiers (`STACK_TIERS.md`): how far one stack's language is from another's.

use std::{fmt, str::FromStr};

/// How far a goal language is from a home stack: it sets the effort and the head start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StackDistance {
    /// Similar model and tooling (Python → PHP).
    Close,
    /// A new type system or runtime model (Python → Go).
    Medium,
    /// A new paradigm (Python → Elixir, Rust).
    Far,
}

impl StackDistance {
    /// Every distance, nearest first.
    pub const ALL: [Self; 3] = [Self::Close, Self::Medium, Self::Far];

    /// The word the client shows ("Close").
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Close => "Close",
            Self::Medium => "Medium",
            Self::Far => "Far",
        }
    }

    /// The text stored in `stack_distances.distance` and used as the key in `stack_tiers.json`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Close => "close",
            Self::Medium => "medium",
            Self::Far => "far",
        }
    }
}

/// Text that names no [`StackDistance`].
#[derive(Debug, thiserror::Error)]
#[error("unknown stack distance: {0}")]
pub struct UnknownStackDistance(String);

impl FromStr for StackDistance {
    type Err = UnknownStackDistance;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|distance| distance.as_str() == text)
            .ok_or_else(|| UnknownStackDistance(text.to_owned()))
    }
}

impl fmt::Display for StackDistance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances_round_trip_through_text() {
        for distance in StackDistance::ALL {
            assert_eq!(
                distance.as_str().parse::<StackDistance>().ok(),
                Some(distance)
            );
            assert_eq!(distance.to_string(), distance.as_str());
            assert_eq!(distance.label().to_lowercase(), distance.as_str());
        }
        let unknown = "near".parse::<StackDistance>().unwrap_err();
        assert_eq!(unknown.to_string(), "unknown stack distance: near");
    }
}
