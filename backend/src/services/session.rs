//! `SessionService`: who a browser is signed in as, signing in as one of its profiles or as the
//! demo user, signing out (routes 16–18), and the guard of every user route. No passwords: a
//! profile belongs to the browsers that hold a key for it. In the API, a browser's own session
//! is `current`.

mod demo;

pub use demo::DemoJourney;

use std::sync::Arc;

use tokio::sync::Mutex;

use crate::domain::demo::ANA;
use crate::domain::{SessionToken, User, UserId};
use crate::ports::SessionRepository;
use crate::services::user::{UserProfile, UserService};
use crate::services::{ServiceError, ServiceResult};

/// A browser only ever names its own session.
const CURRENT: &str = "current";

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

/// The session use cases.
#[derive(Debug)]
pub struct SessionService {
    sessions: Arc<dyn SessionRepository>,
    users: Arc<UserService>,
    demo: DemoJourney,
    /// Held while the demo user is rebuilt: one browser at a time.
    rebuilding: Mutex<()>,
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
            rebuilding: Mutex::new(()),
        }
    }

    /// Lets a request for `user`'s data pass only when the browser is signed in as them: 401
    /// without an open session, 404 for anyone else's id (it never tells whether they exist).
    pub async fn guard(&self, token: Option<&SessionToken>, user: UserId) -> ServiceResult<()> {
        match self.user(token).await? {
            None => Err(ServiceError::SignedOut),
            Some(own) if own == user => Ok(()),
            Some(_) => Err(ServiceError::NotFound("user")),
        }
    }

    /// Who the browser is signed in as, if anyone.
    pub async fn user(&self, token: Option<&SessionToken>) -> ServiceResult<Option<UserId>> {
        match token {
            Some(token) => Ok(self.sessions.current(token).await?),
            None => Ok(None),
        }
    }

    /// The key a new session is opened under: the browser's own when it is known here, else a
    /// new one (a key someone else made up is never accepted).
    pub async fn key(&self, token: Option<SessionToken>) -> ServiceResult<SessionToken> {
        match token {
            Some(token) if !self.sessions.profiles(&token).await?.is_empty() => Ok(token),
            _ => Ok(SessionToken::random()),
        }
    }

    /// The browser's session `id` (only `current` exists); 404 for any other id.
    pub async fn get(&self, id: &str, token: Option<&SessionToken>) -> ServiceResult<SessionView> {
        if id != CURRENT {
            return Err(ServiceError::NotFound("session"));
        }
        let user = match self.user(token).await? {
            Some(user) => Some(self.users.get(user).await?),
            None => None,
        };
        let profiles = match token {
            Some(token) => self.sessions.profiles(token).await?,
            None => Vec::new(),
        };
        Ok(SessionView { user, profiles })
    }

    /// Signs the browser in and returns its key; 404 for a profile that is not its own.
    pub async fn create(
        &self,
        start: SessionStart,
        token: Option<SessionToken>,
    ) -> ServiceResult<(SessionToken, SessionView)> {
        let token = self.key(token).await?;
        let _one_at_a_time = match start {
            SessionStart::Demo => Some(self.rebuilding.lock().await),
            SessionStart::User(_) => None,
        };
        let user = match start {
            SessionStart::User(user) => {
                let own = self.sessions.profiles(&token).await?;
                let known = own.iter().any(|profile| profile.id == user);
                known
                    .then_some(user)
                    .ok_or(ServiceError::NotFound("user"))?
            }
            SessionStart::Demo => {
                self.users.reset_demo().await?;
                self.demo.build().await?;
                ANA
            }
        };
        self.sessions.open(&token, user).await?;
        let view = self.get(CURRENT, Some(&token)).await?;
        Ok((token, view))
    }

    /// Signs the browser out; its profiles stay. 404 for an id other than `current`.
    pub async fn delete(&self, id: &str, token: Option<&SessionToken>) -> ServiceResult<()> {
        if id != CURRENT {
            return Err(ServiceError::NotFound("session"));
        }
        match token {
            Some(token) => Ok(self.sessions.close(token).await?),
            None => Ok(()),
        }
    }
}
