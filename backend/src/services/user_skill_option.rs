//! `UserSkillOptionService`: the skills a user can add to the profile, searched (route 25).

use std::collections::HashSet;
use std::sync::Arc;

use crate::domain::graph::{SearchScope, SkillGraph, SkillOption, search};
use crate::domain::{FieldErrors, Page, PageRequest, SkillId, UserId};
use crate::ports::{SkillRepository, UserRepository, UserSkillRepository};
use crate::services::ServiceResult;

/// Why a held skill is listed but not pickable.
const HELD: &str = "You have it";

/// Searches skills for one user.
#[derive(Debug)]
pub struct UserSkillOptionService {
    users: Arc<dyn UserRepository>,
    user_skills: Arc<dyn UserSkillRepository>,
    skills: Arc<dyn SkillRepository>,
}

impl UserSkillOptionService {
    /// A service over the user, profile skill and skill repositories.
    #[must_use]
    pub fn new(
        users: Arc<dyn UserRepository>,
        user_skills: Arc<dyn UserSkillRepository>,
        skills: Arc<dyn SkillRepository>,
    ) -> Self {
        Self {
            users,
            user_skills,
            skills,
        }
    }

    /// Matches for `request.q`: held skills greyed out ("You have it"), parents the user lacks
    /// with each, then "add as custom". `purpose` is where the skill goes: `None` for Profile.
    /// 404 for an unknown user, 422 for a purpose this API does not know.
    pub async fn list(
        &self,
        user: UserId,
        request: &PageRequest,
        purpose: Option<&str>,
    ) -> ServiceResult<Page<SkillOption>> {
        if let Some(purpose) = purpose {
            let mut errors = FieldErrors::default();
            errors.add("for", format!("Unknown purpose: {purpose}."));
            errors.finish()?;
        }
        self.users.get(user).await?;
        let held: HashSet<SkillId> = self
            .user_skills
            .list(user)
            .await?
            .into_iter()
            .map(|skill| skill.skill_id)
            .collect();
        let graph = SkillGraph::new(self.skills.graph().await?);
        let scope = SearchScope {
            taken: held.iter().map(|&id| (id, HELD.to_owned())).collect(),
            have: held,
            offer_custom: true,
            ..SearchScope::default()
        };
        Ok(search(&graph, &scope, request))
    }
}
