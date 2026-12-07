//! DTOs for `/api/v1/users/{user_id}/roles` (routes 27–30): roles newest first with their
//! linked skills and projects; writes answer with a confirmation line.

use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use crate::domain::UserProject;
use crate::services::experience::Linked as WithLinks;
use crate::services::user_role::RoleView;

mod linked;
mod write;

pub use linked::{LearningSkill, LinkedSkill, links};
pub use write::{
    SkillLink, UserRoleCreate, UserRoleProjectInput, UserRoleSaved, UserRoleUpdate, link_inputs,
};

/// `GET …/roles`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserRoleList {
    /// Current first, then newest.
    pub items: Vec<UserRole>,
    /// "Imported from ana-cv.pdf · 2 roles, 2 projects"; `null` when added by hand.
    pub import_note: Option<String>,
}

/// A role ("Backend Engineer · Shopwave · 2021–Present").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserRole {
    /// The role.
    pub id: Uuid,
    /// The job title.
    pub title: String,
    /// "" when not given.
    pub company: String,
    /// "2021–Present".
    pub period: String,
    /// Still running.
    pub current: bool,
    /// The first year.
    pub start_year: u16,
    /// The last year; `null` while current.
    pub end_year: Option<u16>,
    /// Its skills, parents first.
    pub skills: Vec<LinkedSkill>,
    /// Skills being learned for it.
    pub learning: Vec<LearningSkill>,
    /// The projects built in it.
    pub projects: Vec<UserRoleProject>,
}

/// A project as its role's edit form shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserRoleProject {
    /// The project.
    pub id: Uuid,
    /// Its name.
    pub name: String,
    /// Its summary.
    pub summary: String,
    /// The first year.
    pub start_year: u16,
    /// The last year; `null` while ongoing.
    pub end_year: Option<u16>,
    /// Its skills, parents first.
    pub skills: Vec<LinkedSkill>,
}

impl From<WithLinks<UserProject>> for UserRoleProject {
    fn from(WithLinks { item, skills }: WithLinks<UserProject>) -> Self {
        Self {
            id: item.id.0,
            name: item.name,
            summary: item.summary,
            start_year: item.span.start,
            end_year: item.span.end,
            skills: links(skills),
        }
    }
}

impl From<RoleView> for UserRole {
    fn from(RoleView { role, projects }: RoleView) -> Self {
        let item = role.item;
        Self {
            id: item.id.0,
            period: item.span.period(),
            current: item.span.is_current(),
            start_year: item.span.start,
            end_year: item.span.end,
            title: item.title,
            company: item.company,
            skills: links(role.skills),
            learning: Vec::new(),
            projects: projects.into_iter().map(UserRoleProject::from).collect(),
        }
    }
}
