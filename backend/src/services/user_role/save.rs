//! Saving a role with its skill links and projects in one write; the linked skills join the
//! profile (a level or years never go down).

use super::{UserRoleInput, UserRoleService};
use crate::domain::experience::profile_rows;
use crate::domain::user_project::check_project;
use crate::domain::user_role::{ROLE_PROJECTS_MAX, check_role, job_title_of};
use crate::domain::{FieldErrors, SkillLink, UserId, UserProject, UserRole, UserRoleId};
use crate::ports::Save;
use crate::services::ServiceResult;
use crate::services::experience::{LinkInput, check_names, levels, resolve};
use crate::services::user_project::UserProjectInput;

impl UserRoleService {
    /// Adds a role with its projects; returns its id and the confirmation ("Backend Engineer
    /// added · 2 skills added to your profile"). 422 for invalid fields, 404 for an unknown
    /// user or skill.
    pub async fn create(
        &self,
        user: UserId,
        input: UserRoleInput,
    ) -> ServiceResult<(UserRoleId, String)> {
        self.learned.user(user).await?;
        let id = UserRoleId::new();
        Ok((id, self.save(user, id, input, Save::New).await?))
    }

    /// Rewrites a role: its fields, links and projects (a sent id of one of its own projects
    /// is edited, anything else is new, and its unsent projects are removed). 404 for an
    /// unknown user, role or skill; 422 for invalid fields.
    pub async fn update(
        &self,
        user: UserId,
        role: UserRoleId,
        input: UserRoleInput,
    ) -> ServiceResult<String> {
        self.learned.user(user).await?;
        self.save(user, role, input, Save::Existing).await
    }

    /// Checks, resolves and stores the role.
    async fn save(
        &self,
        user: UserId,
        id: UserRoleId,
        input: UserRoleInput,
        save: Save,
    ) -> ServiceResult<String> {
        let this_year = self.clock.this_year();
        let titles = self.job_titles.list().await?;
        let title = job_title_of(&titles, &input.title);
        let mut errors = FieldErrors::default();
        let (span, company) = (input.span, input.company.trim());
        check_role(
            &mut errors,
            title.as_deref(),
            company,
            span,
            &levels(&input.skills),
            this_year,
        );
        check_names(&mut errors, "skills", &input.skills);
        if input.projects.len() > ROLE_PROJECTS_MAX {
            let message = format!("Add at most {ROLE_PROJECTS_MAX} projects per role.");
            errors.add("projects", message);
        }
        let years_ok = errors.get("startYear").is_none() && errors.get("endYear").is_none();
        // Project years are only checked against role years that are themselves valid.
        let within = years_ok.then_some(&span);
        for (index, project) in input.projects.iter().enumerate() {
            let at = format!("projects.{index}.");
            let text = (project.name.as_str(), project.summary.as_str());
            let (span_in, levels) = (project.span, levels(&project.skills));
            check_project(
                &mut errors,
                &at,
                text,
                span_in,
                &levels,
                (within, this_year),
            );
            check_names(&mut errors, &format!("{at}skills"), &project.skills);
        }
        errors.finish()?;
        let mut lists: Vec<&[LinkInput]> = vec![&input.skills];
        lists.extend(input.projects.iter().map(|p| p.skills.as_slice()));
        let (_, links) = resolve(self.skills.as_ref(), user, &lists).await?;
        let role = UserRole {
            id,
            title: title.unwrap_or_default(),
            company: company.to_owned(),
            span,
            skills: links[0].iter().map(|l| l.skill_id).collect(),
        };
        let projects: Vec<UserProject> = input
            .projects
            .iter()
            .zip(&links[1..])
            .map(|(project, links)| stored(project, id, links))
            .collect();
        let mut items = vec![(links[0].as_slice(), span.years(this_year))];
        for (project, links) in projects.iter().zip(&links[1..]) {
            items.push((links.as_slice(), project.span.years(this_year)));
        }
        let rows = profile_rows(&items);
        let merged = self.roles.save(user, &role, &projects, &rows, save).await?;
        let verb = match save {
            Save::New => "added",
            Save::Existing => "saved",
        };
        Ok(merged.message(&role.title, verb))
    }
}

/// A sent project as stored in role `role`; the repository keeps its id only when it is one of
/// the role's projects.
fn stored(project: &UserProjectInput, role: UserRoleId, links: &[SkillLink]) -> UserProject {
    UserProject {
        id: project.id.unwrap_or_default(),
        role: Some(role),
        name: project.name.trim().to_owned(),
        summary: project.summary.trim().to_owned(),
        span: project.span,
        skills: links.iter().map(|l| l.skill_id).collect(),
    }
}
