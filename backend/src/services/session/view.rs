//! How a browser signs in, and the session as it is read.

use crate::domain::{User, UserId};
use crate::services::user::UserProfile;

/// How to sign in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionStart {
    /// As a profile this browser has signed in as before.
    User(UserId),
    /// As the demo user, reset to the demo data.
    Demo,
}

/// Who is signed in, and who could sign in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionView {
    /// The signed-in user; `None` on a first visit or after signing out.
    pub user: Option<UserProfile>,
    /// The profiles this browser can sign in as.
    pub profiles: Vec<User>,
}

impl SessionView {
    /// Where the app opens: the wizard for nobody, Progress in the middle of a path (that is
    /// where the next step is learned), Profile otherwise.
    #[must_use]
    pub fn start_page(&self) -> &'static str {
        match &self.user {
            None => "/start",
            Some(user) if user.is_learning => "/progress",
            Some(_) => "/profile",
        }
    }
}
