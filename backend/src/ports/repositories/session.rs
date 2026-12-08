//! Sessions (`sessions`): which browser is signed in as whom. A browser is its secret key;
//! adapters store only the key's hash.

use async_trait::async_trait;

use crate::domain::{SessionToken, User, UserId};
use crate::ports::RepoError;

/// Opens and ends sessions.
#[async_trait]
pub trait SessionRepository: Send + Sync + std::fmt::Debug {
    /// Signs the browser in as `user`; its open session ends.
    async fn open(&self, token: &SessionToken, user: UserId) -> Result<(), RepoError>;

    /// Who the browser is signed in as; `None` for an unknown key or after signing out.
    async fn current(&self, token: &SessionToken) -> Result<Option<UserId>, RepoError>;

    /// Every profile the browser has signed in as, oldest first; empty for an unknown key.
    async fn profiles(&self, token: &SessionToken) -> Result<Vec<User>, RepoError>;

    /// Signs the browser out (twice is fine); its profiles stay its own.
    async fn close(&self, token: &SessionToken) -> Result<(), RepoError>;
}
