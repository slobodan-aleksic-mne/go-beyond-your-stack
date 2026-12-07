//! What every journey route reads first: the user's latest goal with its plan as they edited
//! it, fitted to what they know, the path steps, how many are done, and the path versions.

use std::sync::Arc;

use crate::domain::graph::SkillGraph;
use crate::domain::stack_catalog::StackCatalog;
use crate::domain::stack_plan::StackPlan;
use crate::domain::stack_plan::edits::edited;
use crate::domain::stack_plan::fit::Have;
use crate::domain::stack_plan::steps::{done_count, steps_of};
use crate::domain::{StackDistance, User, UserGoal, UserId};
use crate::ports::{
    RepoError, SkillCompletionRepository, SkillRepository, UserCustomSkillDraftRepository,
    UserGapItemRepository, UserGoalRepository, UserPathRepository, UserRepository,
    UserSettingRepository, UserSkillRepository,
};
use crate::services::{ServiceError, ServiceResult};

mod view;

pub use view::Journey;

/// The ports a journey is read through, shared by every journey service.
#[derive(Debug, Clone)]
pub struct Journeys {
    /// `users`.
    pub users: Arc<dyn UserRepository>,
    /// The study plan.
    pub settings: Arc<dyn UserSettingRepository>,
    /// The profile.
    pub user_skills: Arc<dyn UserSkillRepository>,
    /// The skill graph.
    pub skills: Arc<dyn SkillRepository>,
    /// Goals.
    pub goals: Arc<dyn UserGoalRepository>,
    /// Gap edits.
    pub gap_items: Arc<dyn UserGapItemRepository>,
    /// Custom skill drafts.
    pub drafts: Arc<dyn UserCustomSkillDraftRepository>,
    /// Path versions.
    pub paths: Arc<dyn UserPathRepository>,
    /// Progress.
    pub completions: Arc<dyn SkillCompletionRepository>,
    /// The stack catalog.
    pub catalog: Arc<StackCatalog>,
}

impl Journeys {
    /// The user's latest goal as a journey; `None` before any goal. 404 for an unknown user.
    pub async fn latest(&self, user: UserId) -> ServiceResult<Option<Journey>> {
        let profile = self.users.get(user).await?;
        let goals = self.goals.list(user).await?;
        let Some(goal) = goals.first().filter(|g| g.is_active).cloned() else {
            return Ok(None);
        };
        Ok(Some(self.of(profile, goal, &goals).await?))
    }

    /// The user's latest goal as a journey; 404 without one (or for an unknown user).
    pub async fn open(&self, user: UserId) -> ServiceResult<Journey> {
        self.latest(user)
            .await?
            .ok_or(ServiceError::NotFound("goal"))
    }

    /// `goal` as a journey; `goals` are all the user's goals.
    pub async fn of(
        &self,
        user: User,
        goal: UserGoal,
        goals: &[UserGoal],
    ) -> ServiceResult<Journey> {
        let base = self.plan(&goal.goal.stack)?;
        let profile = self.user_skills.list(user.id).await?;
        let reached = self.completions.reached(user.id).await?;
        let mut have: Have = profile.iter().map(|s| s.skill_id).collect();
        // Never learn twice: the skills of another finished goal, the ones added to its gap too.
        for other in goals
            .iter()
            .filter(|g| g.id != goal.id && g.finished_at.is_some())
        {
            let plan = self.plan(&other.goal.stack)?;
            let added = self.gap_items.edits(other.id).await?.added;
            let skills = plan.skills.iter().map(|s| s.skill_id);
            have.extend(
                skills
                    .chain(added.iter().map(|a| a.skill_id))
                    .filter(|id| reached.contains_key(id)),
            );
        }
        let graph = SkillGraph::new(self.skills.graph().await?);
        let edits = self.gap_items.edits(goal.id).await?;
        let tier = self.distance_of(&user, &goal.goal.stack);
        let plan = edited(
            &base,
            &have,
            &edits,
            &graph,
            tier.map(StackDistance::as_str),
        );
        let steps = steps_of(&plan);
        let done = done_count(&steps, &reached);
        let started = match steps.get(done) {
            Some(step) => !(self.completions.ticked(user.id, step.skill_id).await?).is_empty(),
            None => false,
        };
        let settings = self.settings.get(user.id).await?;
        #[allow(clippy::cast_precision_loss)]
        let per_week = settings.study_hours * settings.study_days.len() as f32;
        Ok(Journey {
            versions: self.paths.list(goal.id).await?,
            base,
            tier,
            reached,
            user,
            goal,
            plan,
            steps,
            done,
            started,
            edits,
            have,
            profile,
            per_week,
            graph,
        })
    }

    /// The catalog's plan for `key`; a stored key the catalog lost is corrupt data.
    pub fn plan(&self, key: &str) -> Result<StackPlan, RepoError> {
        self.catalog
            .plans
            .get(key)
            .cloned()
            .ok_or_else(|| RepoError::Corrupt(format!("no plan {key}")))
    }

    /// How far the journey's goal is from the user's home stack; `None` without one.
    #[must_use]
    pub fn distance(&self, journey: &Journey) -> Option<StackDistance> {
        self.distance_of(&journey.user, &journey.goal.goal.stack)
    }

    /// How far plan `key` is from `user`'s home stack.
    fn distance_of(&self, user: &User, key: &str) -> Option<StackDistance> {
        let home = self.catalog.home_chain(user.home_stack.as_deref()?)?;
        self.catalog.distance(&home.row, key)
    }
}
