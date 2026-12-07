//! `PathBadgeService`: one path's badges as Progress showed them (route 49), for the badge
//! dialog on Profile. The path may belong to any of the user's goals, finished ones too.

use std::sync::Arc;

use crate::domain::path_badge::{Badge, badges};
use crate::domain::{UserId, UserPathId};
use crate::services::journey::Journeys;
use crate::services::{ServiceError, ServiceResult};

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
}

impl PathBadgeService {
    /// A service over the journeys.
    #[must_use]
    pub fn new(journeys: Arc<Journeys>) -> Self {
        Self { journeys }
    }

    /// The badges of the goal `path` is a version of; 404 when it is none of the user's.
    pub async fn list(&self, user: UserId, path: UserPathId) -> ServiceResult<PathBadges> {
        let profile = self.journeys.users.get(user).await?;
        let goals = self.journeys.goals.list(user).await?;
        for goal in &goals {
            let versions = self.journeys.paths.list(goal.id).await?;
            if versions.iter().any(|v| v.id == path) {
                let journey = self.journeys.of(profile, goal.clone(), &goals).await?;
                let items = badges(&journey.plan, &journey.steps, journey.done)
                    .into_iter()
                    .map(|b| Badge { is_new: false, ..b })
                    .collect();
                return Ok(PathBadges {
                    title: journey.goal.goal.title,
                    items,
                });
            }
        }
        Err(ServiceError::NotFound("path"))
    }
}
