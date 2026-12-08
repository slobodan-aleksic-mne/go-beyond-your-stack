//! The profile header as it is read, and how it is changed.

use crate::domain::learned::EarnedBadges;
use crate::domain::{User, UserFact};

/// A change to the profile header: a new name, or a new home stack (`Some(None)` clears it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserChange {
    /// Rename.
    Name(String),
    /// Set or clear the home stack.
    HomeStack(Option<String>),
}

/// A user as the profile header shows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserProfile {
    /// The stored user.
    pub user: User,
    /// What the profile drives.
    pub tagline: String,
    /// Experience, home skills, learned on the path, strongest skill.
    pub facts: Vec<UserFact>,
    /// Paths with earned badges.
    pub badges: Vec<EarnedBadges>,
    /// Badges still to earn on the open path.
    pub to_earn: usize,
    /// In the middle of a path.
    pub is_learning: bool,
}
