//! `InMemorySessionRepository`.

use async_trait::async_trait;
use backend::domain::UserId;
use backend::ports::{RepoError, SessionRepository};

use super::Store;

/// Sessions in memory: the newest open one is current.
#[derive(Debug, Clone)]
pub struct InMemorySessionRepository(pub Store);

#[async_trait]
impl SessionRepository for InMemorySessionRepository {
    async fn create(&self, user: UserId) -> Result<(), RepoError> {
        self.0.lock().sessions.push((user, true));
        Ok(())
    }

    async fn current(&self) -> Result<Option<UserId>, RepoError> {
        let tables = self.0.lock();
        let open = tables.sessions.iter().rev().find(|(_, open)| *open);
        Ok(open.map(|(user, _)| *user))
    }

    async fn end_all(&self) -> Result<(), RepoError> {
        for (_, open) in &mut self.0.lock().sessions {
            *open = false;
        }
        Ok(())
    }
}
