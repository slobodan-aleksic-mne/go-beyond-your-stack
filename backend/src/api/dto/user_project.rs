//! DTOs for `/api/v1/users/{user_id}/projects` (routes 31–34): projects with the role they were
//! built in, and the stacks learned on finished paths; writes answer with a confirmation line.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::api::dto::user_role::{LearningSkill, LinkedSkill, SkillLink, link_inputs, links};
use crate::api::dto::user_skill::LearnedBadge;
use crate::domain::{Span, UserProjectId, UserRoleId};
use crate::services::user_project::{ProjectView, UserProjectInput};

/// `GET …/projects`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct UserProjectList {
    /// Oldest first.
    pub items: Vec<UserProject>,
    /// "Stacks learned": finished stack goals, newest first.
    pub stacks: Vec<LearnedStack>,
}

/// A project ("Checkout rewrite · At Shopwave · 2022–2024").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserProject {
    /// The project.
    pub id: Uuid,
    /// Its name.
    pub name: String,
    /// Its summary.
    pub summary: String,
    /// The role it was built in; `null` for a side project.
    pub role_id: Option<Uuid>,
    /// "At Shopwave"; `null` for a side project.
    pub context: Option<String>,
    /// "2022–2024".
    pub period: String,
    /// Still running.
    pub current: bool,
    /// The first year.
    pub start_year: u16,
    /// The last year; `null` while ongoing.
    pub end_year: Option<u16>,
    /// Its skills, parents first.
    pub skills: Vec<LinkedSkill>,
    /// Skills being learned for it.
    pub learning: Vec<LearningSkill>,
    /// Set when finishing a learning path added it.
    pub origin: Option<LearnedBadge>,
}

/// A stack whose learning path is finished.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LearnedStack {
    /// The stack's key.
    pub id: String,
    /// "Elixir / Phoenix".
    pub name: String,
    /// When it was finished.
    pub period: String,
    /// Its skills.
    pub skills: Vec<LinkedSkill>,
    /// Skills being learned for it.
    pub learning: Vec<LearningSkill>,
    /// Only the active goal's stack can grow.
    pub can_learn: bool,
}

/// `POST …/projects`: in a role (inside its years) or a side project.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserProjectCreate {
    /// 1 to 80 characters.
    pub name: String,
    /// At most 300 characters.
    #[serde(default)]
    pub summary: String,
    /// The first year.
    pub start_year: u16,
    /// `null` while ongoing.
    pub end_year: Option<u16>,
    /// The role it was built in; `null` for a side project.
    pub role_id: Option<Uuid>,
    /// The skills it used (at most 12).
    pub skills: Vec<SkillLink>,
}

/// `PUT …/projects/{project_id}`: fields, role and skill links.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct UserProjectUpdate {
    /// The project's fields.
    #[serde(flatten)]
    #[ts(flatten)]
    pub project: UserProjectCreate,
}

/// What a project write changed: "Checkout added · 1 skill added to your profile".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct UserProjectSaved {
    /// The confirmation line.
    pub message: String,
}

impl From<ProjectView> for UserProject {
    fn from(ProjectView { project, context }: ProjectView) -> Self {
        let item = project.item;
        Self {
            id: item.id.0,
            period: item.span.period(),
            current: item.span.is_current(),
            start_year: item.span.start,
            end_year: item.span.end,
            name: item.name,
            summary: item.summary,
            role_id: item.role.map(|role| role.0),
            context,
            skills: links(project.skills),
            learning: Vec::new(),
            origin: None,
        }
    }
}

impl From<UserProjectCreate> for UserProjectInput {
    fn from(project: UserProjectCreate) -> Self {
        Self {
            id: None::<UserProjectId>,
            role: project.role_id.map(UserRoleId),
            name: project.name,
            summary: project.summary,
            span: Span {
                start: project.start_year,
                end: project.end_year,
            },
            skills: link_inputs(project.skills),
        }
    }
}
