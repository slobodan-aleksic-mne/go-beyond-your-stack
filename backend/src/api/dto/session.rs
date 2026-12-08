//! DTOs for `/api/v1/sessions` (routes 16–18). A browser's own session is `current`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::api::dto::user::User;
use crate::domain::{self, UserId};
use crate::services::session::{SessionStart, SessionView};

/// Who is signed in, and who can sign back in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Session {
    /// Someone is signed in.
    pub signed_in: bool,
    /// The signed-in user; `null` on a first visit or after signing out.
    pub user: Option<User>,
    /// The profiles this browser can sign in as.
    pub profiles: Vec<SessionProfile>,
    /// Where the app opens: "/start", "/profile", or "/progress" in the middle of a path.
    pub start_page: &'static str,
}

/// A saved profile to sign in as.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SessionProfile {
    /// The user's id.
    pub user_id: Uuid,
    /// The user's name.
    pub name: String,
    /// The home stack chain; empty for none.
    pub home_stack: String,
}

/// Sign in as one of this browser's profiles (`{ userId }`) or as the demo user (`{ demo: true }`).
#[derive(Debug, Clone, Copy, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum SessionCreate {
    /// `{ userId }`.
    User {
        /// The profile to sign in as.
        #[serde(rename = "userId")]
        user_id: Uuid,
    },
    /// `{ demo: true }`.
    Demo {
        /// Always `true`.
        demo: bool,
    },
}

impl From<SessionCreate> for SessionStart {
    fn from(body: SessionCreate) -> Self {
        match body {
            SessionCreate::User { user_id } => Self::User(UserId(user_id)),
            SessionCreate::Demo { .. } => Self::Demo,
        }
    }
}

impl From<domain::User> for SessionProfile {
    fn from(user: domain::User) -> Self {
        Self {
            user_id: user.id.0,
            name: user.name,
            home_stack: user.home_stack.unwrap_or_default(),
        }
    }
}

impl From<SessionView> for Session {
    fn from(view: SessionView) -> Self {
        Self {
            start_page: view.start_page(),
            signed_in: view.user.is_some(),
            user: view.user.map(User::from),
            profiles: view
                .profiles
                .into_iter()
                .map(SessionProfile::from)
                .collect(),
        }
    }
}
