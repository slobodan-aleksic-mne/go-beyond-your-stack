//! `LearnedService`: what the user's learning paths gave them, for the Profile services (header,
//! skills, experience). Read from every goal's journey; nothing is stored. No route of its own.

use std::collections::HashSet;
use std::sync::Arc;

use crate::domain::learned::{EarnedBadges, Learned, LearnedStack, aim};
use crate::domain::path_badge::badges;
use crate::domain::stack_catalog::goal_label;
use crate::domain::{GoalKind, SkillId, User, UserId, UserSkill};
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

    /// Everything the paths gave the user; 404 for an unknown user.
    pub async fn get(&self, id: UserId) -> ServiceResult<Learned> {
        let user = self.user(id).await?;
        let goals = self.journeys.goals.list(id).await?;
        let levels = self.journeys.completions.levels(id).await?;
        let mut learned = Learned::default();
        for goal in &goals {
            let stack = goal_label(&self.journeys.catalog.plans, &goal.goal.stack);
            if goal.is_active {
                learned.aim = Some(aim(goal, &stack, user.home_stack.as_deref()));
            }
            let journey = (self.journeys)
                .of(user.clone(), goal.clone(), &goals)
                .await?;
            let Some(version) = journey.versions.last() else {
                continue;
            };
            // Completion is not mastery: the level is the one the user set, or carried over.
            let skills: Vec<UserSkill> = (journey.steps[..journey.done].iter())
                .filter_map(|step| {
                    let skill = step.skill.as_ref()?;
                    let level = levels.get(&step.skill_id).copied();
                    Some(UserSkill {
                        skill_id: step.skill_id,
                        name: step.short.clone(),
                        level: level.unwrap_or(skill.base),
                        years: 0,
                    })
                })
                .collect();
            for skill in skills.iter().filter(|s| s.level > 0) {
                learned.add(skill.clone());
            }
            let all = badges(&journey.plan, &journey.steps, journey.done);
            let (earned, open): (Vec<_>, Vec<_>) = all.into_iter().partition(|b| b.earned);
            if goal.is_open() {
                learned.to_earn = open.len();
            }
            if !earned.is_empty() {
                learned.badges.push(EarnedBadges {
                    path: version.id,
                    title: goal.goal.title.clone(),
                    stack: stack.clone(),
                    badges: earned.into_iter().map(|b| b.title).collect(),
                });
            }
            if let (GoalKind::Stack, Some(finished_at)) = (goal.goal.kind, goal.finished_at) {
                learned.stacks.push(LearnedStack {
                    key: goal.goal.stack.clone(),
                    name: stack,
                    finished_at,
                    skills,
                });
            }
        }
        Ok(learned)
    }
}
