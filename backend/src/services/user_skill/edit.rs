//! Changing a profile skill's level and years, and removing a skill with what builds on it.

use std::collections::HashSet;

use super::{UserSkillService, UserSkillView};
use crate::domain::graph::SkillGraph;
use crate::domain::{FieldErrors, SkillFilter, SkillId, SkillSort, UserId};
use crate::ports::RepoError;
use crate::services::{ServiceError, ServiceResult};

impl UserSkillService {
    /// Sets a skill's level, and its years when given and no role or project gives them (those
    /// years are derived, so sent ones are ignored). A skill a path taught is not a profile
    /// skill: its level is kept with its progress (years do not apply). 422 for invalid values,
    /// 404 when the user neither has it nor finished a step of it.
    pub async fn update(
        &self,
        user: UserId,
        skill: SkillId,
        level: u8,
        years: Option<u8>,
    ) -> ServiceResult<UserSkillView> {
        let roles = self.roles.list(user).await?;
        let projects = self.projects.list(user).await?;
        let linked = roles.iter().any(|r| r.skills.contains(&skill))
            || projects.iter().any(|p| p.skills.contains(&skill));
        let years = years.filter(|_| !linked);
        let mut errors = FieldErrors::default();
        errors.level("level", level);
        if let Some(years) = years {
            errors.years("years", years);
        }
        errors.finish()?;
        match self.user_skills.update(user, skill, level, years).await {
            Err(RepoError::NotFound(_)) => self.learned.set_level(user, skill, level).await?,
            other => other?,
        }
        self.list(user, SkillFilter::default(), SkillSort::default())
            .await
    }

    /// Removes a skill and every held skill that builds on it; 404 when the user lacks it.
    pub async fn delete(&self, user: UserId, skill: SkillId) -> ServiceResult<UserSkillView> {
        let held: Vec<SkillId> = self.held(user).await?.into_iter().collect();
        if !held.contains(&skill) {
            return Err(ServiceError::NotFound("skill"));
        }
        let graph = SkillGraph::new(self.skills.graph(Some(user)).await?);
        let mut gone = graph.descendants_in(skill, &held);
        gone.push(skill);
        self.user_skills.remove(user, &gone).await?;
        self.list(user, SkillFilter::default(), SkillSort::default())
            .await
    }

    /// The ids of the user's skills; 404 for an unknown user.
    pub(super) async fn held(&self, user: UserId) -> ServiceResult<HashSet<SkillId>> {
        self.users.get(user).await?;
        let skills = self.user_skills.list(user).await?;
        Ok(skills.into_iter().map(|skill| skill.skill_id).collect())
    }
}
