//! Projects with their skill links (`user_projects`, `user_project_skills`).

use async_trait::async_trait;

use crate::domain::{SkillMerge, UserId, UserProject, UserProjectId, UserSkillInput};
use crate::ports::{RepoError, Save};

/// Reads and writes projects.
#[async_trait]
pub trait UserProjectRepository: Send + Sync + std::fmt::Debug {
    /// The user's projects, oldest first.
    async fn list(&self, user: UserId) -> Result<Vec<UserProject>, RepoError>;

    /// Saves the project (new, or `NotFound("project")` for an update of a missing one) and
    /// adds `profile` to the profile: new skills as given, held ones only ever raised.
    async fn save(
        &self,
        user: UserId,
        project: &UserProject,
        profile: &[UserSkillInput],
        save: Save,
    ) -> Result<SkillMerge, RepoError>;

    /// Removes the project. A missing project is fine.
    async fn delete(&self, user: UserId, project: UserProjectId) -> Result<(), RepoError>;
}
