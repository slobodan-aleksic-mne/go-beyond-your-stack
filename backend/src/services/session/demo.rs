//! Ana's journey for "Skip to demo profile" (AGENTS.md "Demo data") and her jobs, built with the same use
//! cases the app uses, so it always follows the current rules: the Elixir / Phoenix goal, a
//! path without `ExUnit`, two finished steps, then `ExUnit` added, which saves version 2.

use std::sync::Arc;

use crate::domain::demo::{
    ANA, ANA_ADDED, ANA_DONE, ANA_GOAL, ANA_PROJECT, ANA_ROLES, ANA_SKILLS, ANA_TICKED,
};
use crate::domain::user_goal::GoalChoice;
use crate::domain::{SkillId, Span};
use crate::services::experience::LinkInput;
use crate::services::journey::Journeys;
use crate::services::user_gap_item::GapAdd;
use crate::services::user_project::UserProjectInput;
use crate::services::user_role::UserRoleInput;
use crate::services::user_skill::NewSkill;
use crate::services::{
    ServiceError, ServiceResult, SkillCompletionService, UserGapItemService, UserGoalService,
    UserPathService, UserRoleService,
};

/// Builds the demo user's goal, path and progress on her freshly reset profile.
#[derive(Debug)]
pub struct DemoJourney {
    /// Reads the open goal's steps and ticks exercise items.
    pub journeys: Arc<Journeys>,
    /// Adds her jobs.
    pub roles: Arc<UserRoleService>,
    /// Chooses the goal.
    pub goals: Arc<UserGoalService>,
    /// Edits the gap.
    pub gap: Arc<UserGapItemService>,
    /// Builds the path.
    pub paths: Arc<UserPathService>,
    /// Marks steps done.
    pub completions: Arc<SkillCompletionService>,
}

/// `names` as links at the level Ana has in each.
fn links(names: &[&str]) -> Vec<LinkInput> {
    let held = ANA_SKILLS.iter().filter(|(name, ..)| names.contains(name));
    held.map(|(name, level, _)| LinkInput {
        skill: NewSkill::Custom((*name).into()),
        level: *level,
    })
    .collect()
}

impl DemoJourney {
    /// Takes Ana from her profile to path version 2 with Ecto in progress. Each step is its
    /// own write; signing in to the demo again starts over.
    pub async fn build(&self) -> ServiceResult<()> {
        for (title, company, start, end, skills) in ANA_ROLES {
            let (name, summary, from, to, used) = ANA_PROJECT;
            let project = UserProjectInput {
                id: None,
                role: None,
                name: name.into(),
                summary: summary.into(),
                span: Span {
                    start: from,
                    end: Some(to),
                },
                skills: links(used),
            };
            let role = UserRoleInput {
                title: title.into(),
                company: company.into(),
                span: Span { start, end },
                skills: links(skills),
                // She built it at her current job.
                projects: if end.is_none() { vec![project] } else { vec![] },
            };
            self.roles.create(ANA, role).await?;
        }
        let stack = ANA_GOAL.to_owned();
        self.goals.create(ANA, &GoalChoice::Stack { stack }).await?;
        let journey = self.journeys.open(ANA).await?;
        let added = (journey.base.skills.iter()).find(|s| s.id == ANA_ADDED);
        let added = added.ok_or(ServiceError::NotFound("demo skill"))?.skill_id;
        self.gap.delete(ANA, added, None).await?;
        self.paths.create(ANA).await?;
        let trail = self.journeys.open(ANA).await?.trail;
        let done = &self.journeys.completions;
        for (step, level) in trail.all().iter().zip(ANA_DONE) {
            self.tick(step.skill_id, 3).await?;
            self.completions.create(ANA, step.skill_id).await?;
            done.set_level(ANA, step.skill_id, level).await?;
        }
        let next = trail.all().get(ANA_DONE.len());
        let next = next.ok_or(ServiceError::NotFound("demo step"))?;
        self.tick(next.skill_id, ANA_TICKED).await?;
        self.gap.create(ANA, &GapAdd::Skill(added), None).await?;
        for version in self.paths.list(ANA).await? {
            self.paths.see(ANA, version.id).await?;
        }
        Ok(())
    }

    /// Ticks the first `count` exercise items of `skill`.
    async fn tick(&self, skill: SkillId, count: u8) -> ServiceResult<()> {
        for item in 0..count {
            let completions = &self.journeys.completions;
            completions.tick(ANA, skill, item, true).await?;
        }
        Ok(())
    }
}
