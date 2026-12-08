//! Saving a project: checked (inside its role's years when it has a role), its links resolved,
//! and its skills joined to the profile.

use super::UserProjectInput;
use super::UserProjectService;
use crate::domain::experience::profile_rows;
use crate::domain::user_project::check_project;
use crate::domain::user_role::ROLE_PROJECTS_MAX;
use crate::domain::{FieldErrors, UserId, UserProject, UserProjectId};
use crate::ports::Save;
use crate::services::ServiceResult;
use crate::services::experience::{check_names, levels, resolve};

impl UserProjectService {
    /// Adds a project (`input.id` is ignored); returns its id and the confirmation. 422 for
    /// invalid fields, a role that no longer exists or one that is full; 404 for an unknown
    /// user or skill.
    pub async fn create(
        &self,
        user: UserId,
        input: UserProjectInput,
    ) -> ServiceResult<(UserProjectId, String)> {
        self.learned.user(user).await?;
        let id = UserProjectId::new();
        Ok((id, self.save(user, id, input, Save::New).await?))
    }

    /// Rewrites a project: fields, role and links. 404 for an unknown user, project (checked
    /// inside the write) or skill.
    pub async fn update(
        &self,
        user: UserId,
        id: UserProjectId,
        input: UserProjectInput,
    ) -> ServiceResult<String> {
        self.learned.user(user).await?;
        self.save(user, id, input, Save::Existing).await
    }

    /// Checks, resolves and stores the project.
    async fn save(
        &self,
        user: UserId,
        id: UserProjectId,
        input: UserProjectInput,
        save: Save,
    ) -> ServiceResult<String> {
        let this_year = self.clock.this_year();
        let projects = self.projects.list(user).await?;
        let roles = self.roles.list(user).await?;
        let role = input
            .role
            .map(|wanted| roles.iter().find(|r| r.id == wanted));
        let mut errors = FieldErrors::default();
        if role.is_some_and(|found| found.is_none()) {
            errors.add("roleId", "This role no longer exists. Pick another one.");
        }
        let others = projects
            .iter()
            .filter(|p| p.id != id && p.role == input.role);
        if input.role.is_some() && others.count() >= ROLE_PROJECTS_MAX {
            let message = format!("This role has {ROLE_PROJECTS_MAX} projects already.");
            errors.add("roleId", message);
        }
        let within = role.flatten().map(|r| &r.span);
        let text = (input.name.as_str(), input.summary.as_str());
        let levels = levels(&input.skills);
        check_project(
            &mut errors,
            "",
            text,
            input.span,
            &levels,
            (within, this_year),
        );
        check_names(&mut errors, "skills", &input.skills);
        errors.finish()?;
        let (_, links) = resolve(self.skills.as_ref(), user, &[&input.skills]).await?;
        let project = UserProject {
            id,
            role: input.role,
            name: input.name.trim().to_owned(),
            summary: input.summary.trim().to_owned(),
            span: input.span,
            skills: links[0].iter().map(|l| l.skill_id).collect(),
        };
        let rows = profile_rows(&[(&links[0], input.span.years(this_year))]);
        let merged = self.projects.save(user, &project, &rows, save).await?;
        let verb = match save {
            Save::New => "added",
            Save::Existing => "saved",
        };
        Ok(merged.message(&project.name, verb))
    }
}
