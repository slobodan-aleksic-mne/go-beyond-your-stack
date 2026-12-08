//! `LearnedService`: what the user's learning paths gave them, for the Profile services (header,
//! skills, experience). Read from every goal's saved path; nothing more is stored. No route of its own.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::domain::graph::SkillGraph;
use crate::domain::learned::{EarnedBadges, Learned, LearnedStack, Taught, aim, taught};
use crate::domain::path_badge::badges;
use crate::domain::stack_catalog::goal_label;
use crate::domain::stack_plan::StackPlan;
use crate::domain::stack_plan::fit::Have;
use crate::domain::{GoalKind, SkillId, User, UserGoal, UserId, UserPathId, UserSkill};
use crate::services::ServiceResult;
use crate::services::journey::Journeys;

/// Reads what the paths taught.
#[derive(Debug)]
pub struct LearnedService {
    journeys: Arc<Journeys>,
}

impl LearnedService {
    /// A service over the journeys.
    #[must_use]
    pub fn new(journeys: Arc<Journeys>) -> Self {
        Self { journeys }
    }

    /// The user; 404 for an unknown id.
    pub async fn user(&self, id: UserId) -> ServiceResult<User> {
        Ok(self.journeys.users.get(id).await?)
    }

    /// Sets the user's level for a skill a path taught them; 404 when none did.
    pub async fn set_level(&self, user: UserId, skill: SkillId, level: u8) -> ServiceResult<()> {
        Ok((self.journeys.completions)
            .set_level(user, skill, level)
            .await?)
    }

    /// Every skill whose step is done on any path, with or without a level.
    pub async fn finished(&self, user: UserId) -> ServiceResult<HashSet<SkillId>> {
        let reached = self.journeys.completions.reached(user).await?;
        Ok(reached.into_keys().collect())
    }

    /// What the path version `path` of `goal` taught a user with `have` on their profile.
    pub(super) async fn taught(
        &self,
        goal: &UserGoal,
        path: UserPathId,
        graph: &SkillGraph,
        have: &Have,
        reached: &HashMap<SkillId, u8>,
    ) -> ServiceResult<(StackPlan, Taught)> {
        let base = self.journeys.plan(goal, graph, &Have::new(), reached)?;
        let saved = self.journeys.paths.steps(path).await?;
        let taught = taught(&base, &saved, graph, have, reached);
        Ok((base, taught))
    }

    /// Everything the paths gave the user, from the versions saved at the time; 404 for an
    /// unknown user. A goal whose stack the catalog lost is logged and left out.
    pub async fn get(&self, id: UserId) -> ServiceResult<Learned> {
        let user = self.user(id).await?;
        let goals = self.journeys.goals.list(id).await?;
        if goals.is_empty() {
            return Ok(Learned::default());
        }
        let reached = self.journeys.completions.reached(id).await?;
        let levels = self.journeys.completions.levels(id).await?;
        let profile = self.journeys.user_skills.list(id).await?;
        let have: Have = profile.iter().map(|s| s.skill_id).collect();
        let graph = SkillGraph::new(self.journeys.skills.graph(Some(id)).await?);
        let mut learned = Learned::default();
        // Oldest first, so a skill keeps the place it was first learned at.
        for goal in goals.iter().rev() {
            let stack = goal_label(&self.journeys.catalog.plans, &goal.goal.stack);
            if goal.is_active {
                learned.aim = Some(aim(goal, &stack, user.home_stack.as_deref()));
            }
            let Some(version) = self.journeys.paths.list(goal.id).await?.pop() else {
                continue;
            };
            learned.is_learning |= goal.is_open();
            let read = self.taught(goal, version.id, &graph, &have, &reached).await;
            let Ok((base, path)) = read else {
                tracing::warn!(stack = goal.goal.stack, "no plan for a stored goal");
                continue;
            };
            // Completion is not mastery: the level is the one the user set, or the plan's
            // carry-over.
            let level = |id: SkillId| {
                let carried = base.skills.iter().find(|s| s.skill_id == id);
                let set = levels.get(&id).copied();
                set.unwrap_or_else(|| carried.map_or(0, |s| s.base))
            };
            let skills: Vec<UserSkill> = (path.steps[..path.done].iter())
                .filter(|step| step.skill.is_some())
                .map(|step| UserSkill {
                    skill_id: step.skill_id,
                    name: step.short.clone(),
                    level: level(step.skill_id),
                    years: 0,
                })
                .collect();
            for skill in skills.iter().filter(|s| s.level > 0) {
                learned.add(skill.clone());
            }
            let all = badges(&path.plan, &path.steps, path.done);
            let (earned, open): (Vec<_>, Vec<_>) = all.into_iter().partition(|b| b.earned);
            if goal.is_open() {
                learned.to_earn = open.len();
            }
            learned.earn(EarnedBadges {
                path: version.id,
                title: goal.goal.title.clone(),
                stack: stack.clone(),
                badges: earned.into_iter().map(|b| b.title).collect(),
            });
            if let (GoalKind::Stack, Some(finished_at)) = (goal.goal.kind, goal.finished_at) {
                learned.stacks.push(LearnedStack {
                    key: goal.goal.stack.clone(),
                    name: stack,
                    finished_at,
                    skills,
                });
            }
        }
        learned.badges.reverse();
        learned.stacks.reverse();
        Ok(learned)
    }
}
