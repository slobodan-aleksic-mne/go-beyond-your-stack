//! `InMemoryUserRoleRepository`.

use async_trait::async_trait;
use backend::domain::{
    SkillMerge, UserId, UserProject, UserProjectId, UserRole, UserRoleId, UserSkillInput,
};
use backend::ports::{RepoError, Save, UserRoleRepository};

use super::Store;
use super::user_project::upsert;

/// Roles in memory.
#[derive(Debug, Clone)]
pub struct InMemoryUserRoleRepository(pub Store);

#[async_trait]
impl UserRoleRepository for InMemoryUserRoleRepository {
    async fn list(&self, user: UserId) -> Result<Vec<UserRole>, RepoError> {
        let tables = self.0.lock();
        let mine = tables.roles.iter().filter(|(u, _)| *u == user);
        Ok(mine.map(|(_, r)| r.clone()).collect())
    }

    async fn save(
        &self,
        user: UserId,
        role: &UserRole,
        projects: &[UserProject],
        profile: &[UserSkillInput],
        save: Save,
    ) -> Result<SkillMerge, RepoError> {
        let mut tables = self.0.lock();
        tables.user(user)?;
        let row = tables
            .roles
            .iter_mut()
            .find(|(u, r)| *u == user && r.id == role.id);
        match row {
            Some((_, stored)) => *stored = role.clone(),
            None if save == Save::New => tables.roles.push((user, role.clone())),
            None => return Err(RepoError::NotFound("role")),
        }
        let own: Vec<_> = projects
            .iter()
            .map(|p| p.id)
            .filter(|id| {
                tables
                    .projects
                    .iter()
                    .any(|(_, p)| p.id == *id && p.role == Some(role.id))
            })
            .collect();
        tables
            .projects
            .retain(|(_, p)| p.role != Some(role.id) || own.contains(&p.id));
        for project in projects {
            let mut project = project.clone();
            if !own.contains(&project.id) {
                project.id = UserProjectId::new();
            }
            upsert(&mut tables, user, &project, Save::New);
        }
        Ok(tables.merge(user, profile))
    }

    async fn delete(&self, user: UserId, role: UserRoleId) -> Result<(), RepoError> {
        let mut tables = self.0.lock();
        tables.user(user)?;
        tables.roles.retain(|(u, r)| *u != user || r.id != role);
        for (_, project) in &mut tables.projects {
            if project.role == Some(role) {
                project.role = None;
            }
        }
        Ok(())
    }
}
