//! Sessions (`sessions`). No accounts yet: the newest open session is the current one.

use async_trait::async_trait;

use crate::domain::UserId;
use crate::ports::RepoError;

/// Opens and ends sessions.
#[async_trait]
pub trait SessionRepository: Send + Sync + std::fmt::Debug {
    /// Opens a session for `user`, which becomes the current one.
    async fn create(&self, user: UserId) -> Result<(), RepoError>;

    /// The user of the current session; `None` when no session is open.
    async fn current(&self) -> Result<Option<UserId>, RepoError>;

    /// Ends every open session (signing out twice is fine).
    async fn end_all(&self) -> Result<(), RepoError>;
}
