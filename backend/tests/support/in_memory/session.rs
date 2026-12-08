//! `InMemorySessionRepository`.

use async_trait::async_trait;
use backend::domain::{SessionToken, User, UserId};
use backend::ports::{RepoError, SessionRepository};

use super::{Store, Tables};

/// Sessions in memory: at most one open per browser.
#[derive(Debug, Clone)]
pub struct InMemorySessionRepository(pub Store);

/// Signs the browser in as `user`; its open session ends.
pub fn open_in(tables: &mut Tables, token: &SessionToken, user: UserId) {
    end(tables, token);
    tables.sessions.push((token.clone(), user, true));
}

/// Ends the browser's open session, if any.
fn end(tables: &mut Tables, token: &SessionToken) {
    for (own, _, open) in &mut tables.sessions {
        *open &= own != token;
    }
}

#[async_trait]
impl SessionRepository for InMemorySessionRepository {
    async fn open(&self, token: &SessionToken, user: UserId) -> Result<(), RepoError> {
        open_in(&mut self.0.lock(), token, user);
        Ok(())
    }

    async fn current(&self, token: &SessionToken) -> Result<Option<UserId>, RepoError> {
        let tables = self.0.lock();
        let mut open = tables.sessions.iter().filter(|s| s.0 == *token && s.2);
        Ok(open.next().map(|s| s.1))
    }

    async fn profiles(&self, token: &SessionToken) -> Result<Vec<User>, RepoError> {
        let tables = self.0.lock();
        let own = |user: &User| (tables.sessions.iter()).any(|s| s.0 == *token && s.1 == user.id);
        let users = tables.users.iter().map(|(user, _)| user.clone());
        Ok(users.filter(own).collect())
    }

    async fn close(&self, token: &SessionToken) -> Result<(), RepoError> {
        end(&mut self.0.lock(), token);
        Ok(())
    }
}
