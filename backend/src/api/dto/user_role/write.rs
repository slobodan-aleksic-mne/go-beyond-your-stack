//! The role write bodies (a role with its skill links and projects) and the confirmation.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::domain::{SkillId, Span, UserProjectId};
use crate::services::experience::LinkInput;
use crate::services::user_project::UserProjectInput;
use crate::services::user_role::UserRoleInput;
use crate::services::user_skill::NewSkill;

/// A skill to link: a stored skill's id, or any other text (a picked "add as custom" row) for
/// a custom skill created from `name`. `depth` and `learned` from reads are ignored.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SkillLink {
    /// The skill's id, or a client id for a custom one.
    pub skill_id: String,
    /// Its name (the custom skill's name).
    pub name: String,
    /// 1 to 5: the profile's level never goes below it.
    pub level: u8,
}

/// `POST …/roles`: the role, its skills and its projects in one transaction.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserRoleCreate {
    /// A title from `GET /api/v1/job-titles`.
    pub title: String,
    /// Optional.
    #[serde(default)]
    pub company: String,
    /// The first year.
    pub start_year: u16,
    /// `null` while current.
    pub end_year: Option<u16>,
    /// The skills it used (at most 20).
    pub skills: Vec<SkillLink>,
    /// Its projects (at most 10).
    #[serde(default)]
    pub projects: Vec<UserRoleProjectInput>,
}

/// `PUT …/roles/{role_id}`: as a create; the role's projects left out are removed.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct UserRoleUpdate {
    /// The role's fields, links and projects.
    #[serde(flatten)]
    #[ts(flatten)]
    pub role: UserRoleCreate,
}

/// A project sent with its role: with the id of one of its projects it is edited, otherwise
/// created.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UserRoleProjectInput {
    /// One of the role's projects, to edit it.
    pub id: Option<Uuid>,
    /// 1 to 80 characters.
    pub name: String,
    /// At most 300 characters.
    #[serde(default)]
    pub summary: String,
    /// Inside the role's years.
    pub start_year: u16,
    /// `null` while ongoing.
    pub end_year: Option<u16>,
    /// The skills it used (at most 12).
    pub skills: Vec<SkillLink>,
}

/// What a role write changed: "Backend Engineer added · 2 skills added to your profile".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct UserRoleSaved {
    /// The confirmation line.
    pub message: String,
}

impl From<SkillLink> for LinkInput {
    fn from(link: SkillLink) -> Self {
        let skill = match Uuid::parse_str(&link.skill_id) {
            Ok(id) => NewSkill::Known(SkillId(id)),
            Err(_) => NewSkill::Custom(link.name),
        };
        Self {
            skill,
            level: link.level,
        }
    }
}

/// The sent links as the service takes them.
pub fn link_inputs(skills: Vec<SkillLink>) -> Vec<LinkInput> {
    skills.into_iter().map(LinkInput::from).collect()
}

impl From<UserRoleProjectInput> for UserProjectInput {
    fn from(project: UserRoleProjectInput) -> Self {
        Self {
            id: project.id.map(UserProjectId),
            role: None,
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

impl From<UserRoleCreate> for UserRoleInput {
    fn from(role: UserRoleCreate) -> Self {
        Self {
            title: role.title,
            company: role.company,
            span: Span {
                start: role.start_year,
                end: role.end_year,
            },
            skills: link_inputs(role.skills),
            projects: role
                .projects
                .into_iter()
                .map(UserProjectInput::from)
                .collect(),
        }
    }
}
