//! `UserGoalService`: the user's goals with their cards (route 36) and choosing a goal
//! (route 37): the old goal steps aside and an unfinished identical one is resumed.

use std::sync::Arc;

use crate::domain::stack_catalog::goal_label;
use crate::domain::user_goal::{CardFacts, GoalCard, GoalChoice, HomeStackOffer, goal_card};
use crate::domain::{UserGoal, UserId, UserPathId};
use crate::ports::JobTitleRepository;
use crate::services::ServiceResult;
use crate::services::journey::{Journey, Journeys};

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
}

impl UserGoalService {
    /// A service over the journeys and the role titles.
    #[must_use]
    pub fn new(journeys: Arc<Journeys>, titles: Arc<dyn JobTitleRepository>) -> Self {
        Self { journeys, titles }
    }

    /// The current goal with its card; 404 for an unknown user.
    pub async fn list(&self, user: UserId) -> ServiceResult<GoalList> {
        let Some(journey) = self.journeys.latest(user).await? else {
            return Ok(GoalList {
                items: Vec::new(),
                home_stack_offer: None,
            });
        };
        let home_stack_offer = self.offer(&journey);
        Ok(GoalList {
            items: vec![self.item(journey)],
            home_stack_offer,
        })
    }

    /// Makes `choice` the active goal and returns it with its card; 404 for an unknown user,
    /// 422 for an unknown stack or role or a missing project description.
    pub async fn create(&self, user: UserId, choice: &GoalChoice) -> ServiceResult<GoalItem> {
        let profile = self.journeys.users.get(user).await?;
        let roles = self.titles.list().await?;
        let goal = choice.resolve(&self.journeys.catalog, &roles)?;
        let stored = self.journeys.goals.choose(user, &goal).await?;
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

    /// The finished goal's stack as a home stack, for a profile without one.
    fn offer(&self, journey: &Journey) -> Option<HomeStackOffer> {
        if !journey.is_finished() || journey.user.home_stack.is_some() {
            return None;
        }
        // The finished chain ("Rust / Axum", or "Rust" for the language alone) is a home stack.
        let label = goal_label(&self.journeys.catalog.plans, &journey.goal.goal.stack);
        self.journeys
            .catalog
            .home_chain(&label)
            .map(|chain| HomeStackOffer::new(&chain.label))
    }
}
