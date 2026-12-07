//! DTOs for `/api/v1/users` (routes 13–15): the onboarding draft in, the profile header out.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::domain::UserFact as Fact;
use crate::domain::learned::{EarnedBadges, stack_icon};
use crate::services::user::{UserChange, UserProfile};

mod create;

pub use create::{UserCreate, UserCreateSkill};

/// A user: who they are, what the profile drives, badges and four facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct User {
    /// The user's id.
    pub user_id: Uuid,
    /// The user's name.
    pub display_name: String,
    /// The home stack chain; empty for a newcomer.
    pub home_stack: String,
    /// One line on what the profile drives.
    pub tagline: String,
    /// One badge per path with earned badges.
    pub badges: Vec<UserBadge>,
    /// "2 more to earn on Progress"; `null` before there is a path.
    pub badges_to_earn: Option<String>,
    /// Experience, home skills, learned on the path, strongest skill.
    pub facts: Vec<UserFact>,
}

/// The badges earned on one path; a click opens that path's badges.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserBadge {
    /// The path whose badges open on click.
    pub path_id: Uuid,
    /// The path's stack ("PHP / Laravel").
    pub title: String,
    /// A simple-icons slug; `null` for none.
    pub icon: Option<String>,
    /// How many badges were earned.
    pub earned: u32,
    /// The hover text naming the badges.
    pub hint: String,
}

/// One fact under the header.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserFact {
    /// "Experience".
    pub label: String,
    /// "6 years".
    pub value: String,
    /// "in Python / Django".
    pub note: String,
}

/// A rename (`name`) or a new home stack (`homeStack`, empty clears it).
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", untagged)]
#[ts(export)]
pub enum UserUpdate {
    /// `{ homeStack }`.
    HomeStack {
        /// The new chain; empty clears it.
        #[serde(rename = "homeStack")]
        home_stack: String,
    },
    /// `{ name }`.
    Name {
        /// The new name.
        name: String,
    },
}

impl From<UserUpdate> for UserChange {
    fn from(body: UserUpdate) -> Self {
        match body {
            UserUpdate::HomeStack { home_stack } => Self::HomeStack(Some(home_stack)),
            UserUpdate::Name { name } => Self::Name(name),
        }
    }
}

impl From<Fact> for UserFact {
    fn from(Fact { label, value, note }: Fact) -> Self {
        Self { label, value, note }
    }
}

impl From<EarnedBadges> for UserBadge {
    fn from(e: EarnedBadges) -> Self {
        let count = e.badges.len();
        let unit = if count == 1 { "badge" } else { "badges" };
        Self {
            path_id: e.path.0,
            icon: stack_icon(&e.stack).map(str::to_owned),
            earned: u32::try_from(count).unwrap_or(u32::MAX),
            hint: format!("{} · {count} {unit}: {}", e.title, e.badges.join(", ")),
            title: e.title,
        }
    }
}

impl From<UserProfile> for User {
    fn from(profile: UserProfile) -> Self {
        Self {
            user_id: profile.user.id.0,
            display_name: profile.user.name,
            home_stack: profile.user.home_stack.unwrap_or_default(),
            tagline: profile.tagline,
            badges: profile.badges.into_iter().map(UserBadge::from).collect(),
            badges_to_earn: (profile.to_earn > 0)
                .then(|| format!("{} more to earn on Progress", profile.to_earn)),
            facts: profile.facts.into_iter().map(UserFact::from).collect(),
        }
    }
}
