//! `SessionService`: who is signed in, signing in as a saved profile or the demo user, and
//! signing out (routes 16–18). No accounts yet: the one session's id is `current`.

mod demo;

pub use demo::DemoJourney;

use std::sync::Arc;

use crate::domain::demo::ANA;
use crate::domain::{User, UserId};
use crate::ports::SessionRepository;
use crate::services::user::{UserProfile, UserService};
use crate::services::{ServiceError, ServiceResult};

/// The only session id until auth is decided.
const CURRENT: &str = "current";

/// How to sign in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionStart {
    /// As a saved profile.
    User(UserId),
    /// As the demo user, reset to the demo data.
    Demo,
}

/// Who is signed in, and who could sign in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionView {
    /// The signed-in user; `None` on a first visit or after signing out.
    pub user: Option<UserProfile>,
    /// Every saved profile.
    pub profiles: Vec<User>,
}

/// The session use cases.
#[derive(Debug)]
pub struct SessionService {
    sessions: Arc<dyn SessionRepository>,
    users: Arc<UserService>,
    demo: DemoJourney,
}

impl SessionService {
    /// A service over the session repository, the profile use cases and the demo journey.
    #[must_use]
    pub fn new(
        sessions: Arc<dyn SessionRepository>,
        users: Arc<UserService>,
        demo: DemoJourney,
    ) -> Self {
        Self {
            sessions,
            users,
            demo,
        }
    }

    /// The session `id` (only `current` exists); 404 for any other id.
    pub async fn get(&self, id: &str) -> ServiceResult<SessionView> {
        if id != CURRENT {
            return Err(ServiceError::NotFound("session"));
        }
        let user = match self.sessions.current().await? {
            Some(user) => Some(self.users.get(user).await?),
            None => None,
        };
        let profiles = self.users.list().await?;
        Ok(SessionView { user, profiles })
    }

    /// Signs in; 404 for an unknown user.
    pub async fn create(&self, start: SessionStart) -> ServiceResult<SessionView> {
        let user = match start {
            SessionStart::User(user) => {
                self.users.get(user).await?;
                user
            }
            SessionStart::Demo => {
                self.users.reset_demo().await?;
                self.demo.build().await?;
                ANA
            }
        };
        self.sessions.create(user).await?;
        self.get(CURRENT).await
    }

    /// Signs out; the profile stays. 404 for an id other than `current`.
    pub async fn delete(&self, id: &str) -> ServiceResult<()> {
        if id != CURRENT {
            return Err(ServiceError::NotFound("session"));
        }
        Ok(self.sessions.end_all().await?)
    }
}
