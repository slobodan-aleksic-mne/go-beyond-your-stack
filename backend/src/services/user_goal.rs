//! `UserGoalService`: the user's goals with their cards (route 36) and choosing a goal
//! (route 37): the old goal steps aside and an unfinished identical one is resumed.

use std::sync::Arc;

use crate::domain::project_skill::GoalStart;
use crate::domain::user_goal::GoalChoice;
use crate::domain::{UserGoal, UserId, UserPathId};
use crate::ports::JobTitleRepository;
use crate::services::journey::{Journey, Journeys};
use crate::services::{ProjectSkillService, ServiceResult};
use crate::views::user_goal::{CardFacts, GoalCard, HomeStackOffer, goal_card};

/// One goal with its card.
#[derive(Debug, Clone)]
pub struct GoalItem {
    /// The goal.
    pub goal: UserGoal,
    /// Its card.
    pub card: GoalCard,
    /// The latest path version; `None` before the path is built.
    pub path: Option<UserPathId>,
}

/// The user's current goal (active, or just finished) and the home stack offer.
#[derive(Debug, Clone)]
pub struct GoalList {
    /// Newest first: the current goal, or nothing before the first one.
    pub items: Vec<GoalItem>,
    /// Set when the path is finished and the profile has no home stack.
    pub home_stack_offer: Option<HomeStackOffer>,
}

/// The goal use cases.
#[derive(Debug)]
pub struct UserGoalService {
    journeys: Arc<Journeys>,
    titles: Arc<dyn JobTitleRepository>,
    projects: Arc<ProjectSkillService>,
}

impl UserGoalService {
    /// A service over the journeys, the role titles and the project suggestions.
    #[must_use]
    pub fn new(
        journeys: Arc<Journeys>,
        titles: Arc<dyn JobTitleRepository>,
        projects: Arc<ProjectSkillService>,
    ) -> Self {
        Self {
            journeys,
            titles,
            projects,
        }
    }

    /// The current goal with its card; 404 for an unknown user.
    pub async fn list(&self, user: UserId) -> ServiceResult<GoalList> {
        let Some(journey) = self.journeys.latest(user).await? else {
            return Ok(GoalList {
                items: Vec::new(),
                home_stack_offer: None,
            });
        };
        let home_stack_offer = journey.home_stack_offer(&self.journeys.catalog);
        Ok(GoalList {
            items: vec![self.item(journey)],
            home_stack_offer,
        })
    }

    /// Makes `choice` the active goal and returns it with its card; 404 for an unknown user,
    /// 422 for an unknown stack or role or a missing project description. A new project gets
    /// its skill suggestions; one that comes back keeps the ones it has.
    pub async fn create(&self, user: UserId, choice: &GoalChoice) -> ServiceResult<GoalItem> {
        let profile = self.journeys.users.get(user).await?;
        let roles = self.titles.list().await?;
        let goal = choice.resolve(&self.journeys.catalog, &roles)?;
        let goals = self.journeys.goals.list(user).await?;
        let back = (goals.iter()).any(|g| g.finished_at.is_none() && g.is_same(&goal));
        let start = if back {
            GoalStart {
                goal,
                suggestions: None,
            }
        } else {
            let known = self.journeys.user_skills.list(user).await?;
            let learned = self.journeys.completions.reached(user).await?;
            let have = (known.iter().map(|s| s.skill_id)).chain(learned.into_keys());
            let ai = self.journeys.settings.get(user).await?.ai_assistance;
            self.projects.start(goal, &have.collect(), ai).await?
        };
        let stored = self.journeys.goals.choose(user, &start).await?;
        let goals = self.journeys.goals.list(user).await?;
        Ok(self.item(self.journeys.of(profile, stored, &goals).await?))
    }

    /// The card of `journey`.
    fn item(&self, journey: Journey) -> GoalItem {
        let facts = CardFacts {
            goal: &journey.goal.goal,
            plan: &journey.plan,
            steps: &journey.steps,
            done: journey.done,
            version: journey.version(),
            per_week: journey.per_week,
            distance: self.journeys.distance(&journey),
        };
        GoalItem {
            card: goal_card(&facts),
            path: journey.versions.last().map(|v| v.id),
            goal: journey.goal,
        }
    }
}
