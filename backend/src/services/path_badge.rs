//! `PathBadgeService`: one path's badges as Progress showed them (route 49), for the badge
//! dialog on Profile. The path may belong to any of the user's goals, finished ones too.

use std::sync::Arc;

use crate::domain::graph::SkillGraph;
use crate::domain::path_badge::{Badge, badges};
use crate::domain::stack_plan::fit::Have;
use crate::domain::{UserId, UserPathId};
use crate::services::journey::Journeys;
use crate::services::{LearnedService, ServiceError, ServiceResult};

/// One path's badges.
#[derive(Debug, Clone)]
pub struct PathBadges {
    /// The goal's title.
    pub title: String,
    /// Its badges, none of them new.
    pub items: Vec<Badge>,
}

/// The badge use case.
#[derive(Debug)]
pub struct PathBadgeService {
    journeys: Arc<Journeys>,
    learned: Arc<LearnedService>,
}

impl PathBadgeService {
    /// A service over the journeys and what the paths taught (the header counts the same badges).
    #[must_use]
    pub fn new(journeys: Arc<Journeys>, learned: Arc<LearnedService>) -> Self {
        Self { journeys, learned }
    }

    /// The badges of the goal `path` is a version of; 404 when it is none of the user's.
    pub async fn list(&self, user: UserId, path: UserPathId) -> ServiceResult<PathBadges> {
        self.journeys.users.get(user).await?;
        let mut found = None;
        for goal in self.journeys.goals.list(user).await? {
            let versions = self.journeys.paths.list(goal.id).await?;
            let latest = versions.last().map(|v| v.id);
            let is_its = versions.iter().any(|v| v.id == path);
            found = found.or(latest.filter(|_| is_its).map(|latest| (goal, latest)));
        }
        let (goal, latest) = found.ok_or(ServiceError::NotFound("path"))?;
        let reached = self.journeys.completions.reached(user).await?;
        let profile = self.journeys.user_skills.list(user).await?;
        let have: Have = profile.iter().map(|s| s.skill_id).collect();
        let graph = SkillGraph::new(self.journeys.skills.graph(Some(user)).await?);
        let taught = self.learned.taught(&goal, latest, &graph, &have, &reached);
        let (_, path) = taught.await?;
        let items = badges(&path.plan, &path.steps, path.done);
        Ok(PathBadges {
            title: goal.goal.title,
            items: (items.into_iter())
                .map(|b| Badge { is_new: false, ..b })
                .collect(),
        })
    }
}
