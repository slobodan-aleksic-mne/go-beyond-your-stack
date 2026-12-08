//! `UserRoleService`: the roles on Profile → Experience, newest first, each with its linked
//! skills and its projects; saving one with its projects and removing one (routes 27–30).

use std::cmp::Reverse;
use std::sync::Arc;

use crate::domain::experience::linked;
use crate::domain::graph::SkillGraph;
use crate::domain::{Span, UserId, UserProject, UserRole, UserRoleId};
use crate::ports::{
    Clock, JobTitleRepository, SkillRepository, UserProjectRepository, UserRoleRepository,
    UserSkillRepository,
};
use crate::services::experience::{LinkInput, Linked};
use crate::services::user_project::UserProjectInput;
use crate::services::{LearnedService, ServiceResult};

mod save;

/// A role as sent, with its projects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserRoleInput {
    /// A title from the job title list.
    pub title: String,
    /// Optional, at most 80 characters.
    pub company: String,
    /// Its years.
    pub span: Span,
    /// The skills it used (at most 20).
    pub skills: Vec<LinkInput>,
    /// Its projects (at most 10).
    pub projects: Vec<UserProjectInput>,
}

/// A role with its projects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleView {
    /// The role and its skills.
    pub role: Linked<UserRole>,
    /// The projects built in it, oldest first.
    pub projects: Vec<Linked<UserProject>>,
}

/// The role use cases.
#[derive(Debug)]
pub struct UserRoleService {
    learned: Arc<LearnedService>,
    roles: Arc<dyn UserRoleRepository>,
    projects: Arc<dyn UserProjectRepository>,
    user_skills: Arc<dyn UserSkillRepository>,
    skills: Arc<dyn SkillRepository>,
    job_titles: Arc<dyn JobTitleRepository>,
    clock: Arc<dyn Clock>,
}

impl UserRoleService {
    /// A service over what the paths taught, the repositories it reads and writes, and the clock.
    #[must_use]
    pub fn new(
        learned: Arc<LearnedService>,
        roles: Arc<dyn UserRoleRepository>,
        projects: Arc<dyn UserProjectRepository>,
        user_skills: Arc<dyn UserSkillRepository>,
        skills: Arc<dyn SkillRepository>,
        job_titles: Arc<dyn JobTitleRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            learned,
            roles,
            projects,
            user_skills,
            skills,
            job_titles,
            clock,
        }
    }

    /// The user's roles: current first, then by end year and start year, newest first.
    /// 404 for an unknown user.
    pub async fn list(&self, user: UserId) -> ServiceResult<Vec<RoleView>> {
        self.learned.user(user).await?;
        let mut roles = self.roles.list(user).await?;
        let projects = self.projects.list(user).await?;
        let profile = self.user_skills.list(user).await?;
        let learned = self.learned.finished(user).await?;
        let graph = SkillGraph::new(self.skills.graph(Some(user)).await?);
        roles.sort_by_key(|r| Reverse((r.span.end.unwrap_or(u16::MAX), r.span.start)));
        let view = |project: &UserProject| Linked {
            skills: linked(&graph, &project.skills, &profile, &learned),
            item: project.clone(),
        };
        Ok(roles
            .into_iter()
            .map(|role| RoleView {
                projects: projects
                    .iter()
                    .filter(|p| p.role == Some(role.id))
                    .map(view)
                    .collect(),
                role: Linked {
                    skills: linked(&graph, &role.skills, &profile, &learned),
                    item: role,
                },
            })
            .collect())
    }

    /// Removes the role (its projects stay, as side projects); idempotent. 404 for an unknown
    /// user.
    pub async fn delete(&self, user: UserId, role: UserRoleId) -> ServiceResult<()> {
        Ok(self.roles.delete(user, role).await?)
    }
}
