//! `InMemoryUserProjectRepository`.

use async_trait::async_trait;
use backend::domain::{SkillMerge, UserId, UserProject, UserProjectId, UserSkillInput};
use backend::ports::{RepoError, Save, UserProjectRepository};

use super::{Store, Tables};

/// Projects in memory.
#[derive(Debug, Clone)]
pub struct InMemoryUserProjectRepository(pub Store);

/// Writes the project over the user's own row, or as a new one for `Save::New`; `false` when
/// there was nothing to write.
pub fn upsert(tables: &mut Tables, user: UserId, project: &UserProject, save: Save) -> bool {
    let row = tables
        .projects
        .iter_mut()
        .find(|(u, p)| *u == user && p.id == project.id);
    match row {
        Some((_, stored)) => *stored = project.clone(),
        None if save == Save::New => tables.projects.push((user, project.clone())),
        None => return false,
    }
    true
}

#[async_trait]
impl UserProjectRepository for InMemoryUserProjectRepository {
    async fn list(&self, user: UserId) -> Result<Vec<UserProject>, RepoError> {
        let tables = self.0.lock();
        let mine = tables.projects.iter().filter(|(u, _)| *u == user);
        Ok(mine.map(|(_, p)| p.clone()).collect())
    }

    async fn save(
        &self,
        user: UserId,
        project: &UserProject,
        profile: &[UserSkillInput],
        save: Save,
    ) -> Result<SkillMerge, RepoError> {
        let mut tables = self.0.lock();
        tables.user(user)?;
        if !upsert(&mut tables, user, project, save) {
            return Err(RepoError::NotFound("project"));
        }
        Ok(tables.merge(user, profile))
    }

    async fn delete(&self, user: UserId, project: UserProjectId) -> Result<(), RepoError> {
        let mut tables = self.0.lock();
        tables.user(user)?;
        tables
            .projects
            .retain(|(u, p)| *u != user || p.id != project);
        Ok(())
    }
}
