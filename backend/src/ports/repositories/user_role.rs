//! Roles with their skill links (`user_roles`, `user_role_skills`); a role's write also saves
//! its projects and raises the profile, in one transaction.

use async_trait::async_trait;

use crate::domain::{SkillMerge, UserId, UserProject, UserRole, UserRoleId, UserSkillInput};
use crate::ports::{RepoError, Save};

/// Reads and writes roles.
#[async_trait]
pub trait UserRoleRepository: Send + Sync + std::fmt::Debug {
    /// The user's roles in no set order.
    async fn list(&self, user: UserId) -> Result<Vec<UserRole>, RepoError>;

    /// Saves the role (new, or `NotFound("role")` for an update of a missing one), sets its
    /// projects to exactly `projects` (unlisted ones of this role are removed), and adds
    /// `profile` to the profile: new skills as given, held ones only ever raised.
    async fn save(
        &self,
        user: UserId,
        role: &UserRole,
        projects: &[UserProject],
        profile: &[UserSkillInput],
        save: Save,
    ) -> Result<SkillMerge, RepoError>;

    /// Removes the role; its projects stay as side projects. A missing role is fine.
    async fn delete(&self, user: UserId, role: UserRoleId) -> Result<(), RepoError>;
}
