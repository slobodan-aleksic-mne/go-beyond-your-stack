//! `UserSkillService`: the skills on Profile, grouped and sorted, and adding (with the parents
//! the skill builds on), changing and removing them (routes 21–24).

use std::sync::Arc;

use crate::domain::graph::SkillGraph;
use crate::domain::user_skill::check_inputs;
use crate::domain::validation::NAME_MAX;
use crate::domain::{FieldErrors, SkillFilter, SkillId, SkillSort, UserId, UserSkillInput};
use crate::ports::{
    Clock, SkillRepository, UserProjectRepository, UserRepository, UserRoleRepository,
    UserSkillRepository,
};
use crate::services::{LearnedService, ServiceError, ServiceResult};

mod edit;
mod view;

pub use view::{SkillGroup, SkillRow, UserSkillView};

/// The skill to add: a stored one, or a name for a custom one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewSkill {
    /// A graph or custom skill by id.
    Known(SkillId),
    /// A name no skill had when it was searched.
    Custom(String),
}

/// A skill to add with its level and years, and the values for parents it builds on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserSkillCreate {
    /// The skill.
    pub skill: NewSkill,
    /// 1 to 5.
    pub level: u8,
    /// 0 to 60.
    pub years: u8,
    /// Level and years per parent; a missing parent not listed takes the skill's values.
    pub parents: Vec<UserSkillInput>,
}

/// The profile skill use cases.
#[derive(Debug)]
pub struct UserSkillService {
    users: Arc<dyn UserRepository>,
    user_skills: Arc<dyn UserSkillRepository>,
    skills: Arc<dyn SkillRepository>,
    roles: Arc<dyn UserRoleRepository>,
    projects: Arc<dyn UserProjectRepository>,
    learned: Arc<LearnedService>,
    clock: Arc<dyn Clock>,
}

impl UserSkillService {
    /// A service over the user, profile skill, skill, role and
    /// project repositories, what the paths taught, and the clock (linked skills take their years from roles and projects).
    #[must_use]
    pub fn new(
        users: Arc<dyn UserRepository>,
        user_skills: Arc<dyn UserSkillRepository>,
        skills: Arc<dyn SkillRepository>,
        roles: Arc<dyn UserRoleRepository>,
        projects: Arc<dyn UserProjectRepository>,
        learned: Arc<LearnedService>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            users,
            user_skills,
            skills,
            roles,
            projects,
            learned,
            clock,
        }
    }

    /// Adds a skill and the parents the user lacks, parents first. 422 for invalid values,
    /// 404 for an unknown user or skill, 409 when the user has the skill already.
    pub async fn create(
        &self,
        user: UserId,
        input: UserSkillCreate,
    ) -> ServiceResult<UserSkillView> {
        self.users.get(user).await?;
        let mut errors = FieldErrors::default();
        if let NewSkill::Custom(name) = &input.skill {
            errors.text("name", name, NAME_MAX);
        }
        errors.level("level", input.level);
        errors.years("years", input.years);
        check_inputs(&input.parents, &mut errors);
        errors.finish()?;
        let mut graph = SkillGraph::new(self.skills.graph(Some(user)).await?);
        let skill = match input.skill {
            NewSkill::Known(id) if graph.get(id).is_some() => id,
            NewSkill::Known(_) => return Err(ServiceError::NotFound("skill")),
            NewSkill::Custom(name) => {
                if let Some(node) = graph.named(&name) {
                    node.id
                } else {
                    let id = self.skills.find_or_create_custom(name.trim(), user).await?;
                    graph = SkillGraph::new(self.skills.graph(Some(user)).await?);
                    id
                }
            }
        };
        let held = self.held(user).await?;
        if held.contains(&skill) {
            let name = graph.reference(skill).map(|s| s.name).unwrap_or_default();
            return Err(ServiceError::Conflict(format!(
                "{name} is already on your profile."
            )));
        }
        let own = |skill_id| UserSkillInput {
            skill_id,
            level: input.level,
            years: input.years,
        };
        let sent = |parent| input.parents.iter().find(|p| p.skill_id == parent).copied();
        let mut rows: Vec<UserSkillInput> = graph
            .missing_parents(skill, &held)
            .into_iter()
            .map(|parent| sent(parent).unwrap_or_else(|| own(parent)))
            .collect();
        rows.push(own(skill));
        self.user_skills.add(user, &rows).await?;
        self.list(user, SkillFilter::default(), SkillSort::default())
            .await
    }
}
