//! `UserProjectService`: the projects on Profile → Experience, each with the role it was built
//! in; saving one (in a role, inside its years, or on the side) and removing one (31–34).

use std::sync::Arc;

use crate::domain::experience::linked;
use crate::domain::graph::SkillGraph;
use crate::domain::{Span, UserId, UserProject, UserProjectId, UserRole, UserRoleId};
use crate::ports::{
    Clock, SkillRepository, UserProjectRepository, UserRepository, UserRoleRepository,
    UserSkillRepository,
};
use crate::services::ServiceResult;
use crate::services::experience::{LinkInput, Linked};

mod save;

/// A project as sent: inside a role (`role` ignored) or on its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserProjectInput {
    /// Set for an edit of a project the role already has; otherwise a new project.
    pub id: Option<UserProjectId>,
    /// The role it was built in (only for a project saved on its own).
    pub role: Option<UserRoleId>,
    /// 1 to 80 characters.
    pub name: String,
    /// At most 300 characters.
    pub summary: String,
    /// Its years, inside the role's.
    pub span: Span,
    /// The skills it used.
    pub skills: Vec<LinkInput>,
}

/// A project as Experience lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectView {
    /// The project and its skills.
    pub project: Linked<UserProject>,
    /// "At Shopwave" or "As Backend Engineer"; `None` for a side project.
    pub context: Option<String>,
}

/// The project use cases.
#[derive(Debug)]
pub struct UserProjectService {
    users: Arc<dyn UserRepository>,
    roles: Arc<dyn UserRoleRepository>,
    projects: Arc<dyn UserProjectRepository>,
    user_skills: Arc<dyn UserSkillRepository>,
    skills: Arc<dyn SkillRepository>,
    clock: Arc<dyn Clock>,
}

impl UserProjectService {
    /// A service over the repositories it reads and writes, and the clock.
    #[must_use]
    pub fn new(
        users: Arc<dyn UserRepository>,
        roles: Arc<dyn UserRoleRepository>,
        projects: Arc<dyn UserProjectRepository>,
        user_skills: Arc<dyn UserSkillRepository>,
        skills: Arc<dyn SkillRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            users,
            roles,
            projects,
            user_skills,
            skills,
            clock,
        }
    }

    /// The user's projects, oldest first. 404 for an unknown user.
    pub async fn list(&self, user: UserId) -> ServiceResult<Vec<ProjectView>> {
        self.users.get(user).await?;
        let (roles, profile) = (
            self.roles.list(user).await?,
            self.user_skills.list(user).await?,
        );
        let graph = SkillGraph::new(self.skills.graph().await?);
        let role_of = |project: &UserProject| roles.iter().find(|r| Some(r.id) == project.role);
        Ok(self
            .projects
            .list(user)
            .await?
            .into_iter()
            .map(|project| ProjectView {
                context: role_of(&project).map(UserRole::context),
                project: Linked {
                    skills: linked(&graph, &project.skills, &profile),
                    item: project,
                },
            })
            .collect())
    }

    /// Removes the project; idempotent. 404 for an unknown user.
    pub async fn delete(&self, user: UserId, id: UserProjectId) -> ServiceResult<()> {
        Ok(self.projects.delete(user, id).await?)
    }
}
