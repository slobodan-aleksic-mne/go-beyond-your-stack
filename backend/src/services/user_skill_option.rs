//! `UserSkillOptionService`: the skills a user can add to the profile, searched (route 25).

use std::collections::HashSet;
use std::sync::Arc;

use crate::domain::graph::{SearchScope, SkillGraph, SkillOption, search};
use crate::domain::{FieldErrors, Page, PageRequest, SkillId, UserId};
use crate::ports::{SkillRepository, UserRepository, UserSkillRepository};
use crate::services::ServiceResult;
use crate::services::journey::Journeys;

/// Why a held skill is listed but not pickable.
const HELD: &str = "You have it";
/// Why a skill of the open goal's plan is listed but not pickable.
const IN_GAP: &str = "In your gap";
/// The purpose of a search for the gap.
const GAP: &str = "gap";

/// Searches skills for one user.
#[derive(Debug)]
pub struct UserSkillOptionService {
    users: Arc<dyn UserRepository>,
    user_skills: Arc<dyn UserSkillRepository>,
    skills: Arc<dyn SkillRepository>,
    journeys: Arc<Journeys>,
}

impl UserSkillOptionService {
    /// A service over the user, profile skill and skill repositories, and the journeys
    /// (for the gap).
    #[must_use]
    pub fn new(
        users: Arc<dyn UserRepository>,
        user_skills: Arc<dyn UserSkillRepository>,
        skills: Arc<dyn SkillRepository>,
        journeys: Arc<Journeys>,
    ) -> Self {
        Self {
            users,
            user_skills,
            skills,
            journeys,
        }
    }

    /// Matches for `request.q`: held skills greyed out ("You have it"), parents the user lacks
    /// with each, then "add as custom". `purpose` is where the skill goes: `None` for Profile,
    /// "gap" for the open goal's gap (its skills are greyed out too). 404 for an unknown user or
    /// a gap without a goal, 422 for a purpose this API does not know.
    pub async fn list(
        &self,
        user: UserId,
        request: &PageRequest,
        purpose: Option<&str>,
    ) -> ServiceResult<Page<SkillOption>> {
        if purpose == Some(GAP) {
            return self.for_gap(user, request).await;
        }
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
        let graph = SkillGraph::new(self.skills.graph(Some(user)).await?);
        let scope = SearchScope {
            taken: held.iter().map(|&id| (id, HELD.to_owned())).collect(),
            have: held,
            offer_custom: true,
            ..SearchScope::default()
        };
        Ok(search(&graph, &scope, request))
    }
    /// Matches that can join the open goal's gap.
    async fn for_gap(
        &self,
        user: UserId,
        request: &PageRequest,
    ) -> ServiceResult<Page<SkillOption>> {
        let journey = self.journeys.open(user).await?;
        let steps = journey.trail.all().iter().map(|s| s.skill_id);
        let mut scope = SearchScope {
            taken: (steps.clone()).map(|id| (id, IN_GAP.to_owned())).collect(),
            have: steps.chain(journey.have.iter().copied()).collect(),
            offer_custom: true,
            ..SearchScope::default()
        };
        (scope.taken).extend(journey.have.iter().map(|&id| (id, HELD.to_owned())));
        Ok(search(&journey.graph, &scope, request))
    }
}
