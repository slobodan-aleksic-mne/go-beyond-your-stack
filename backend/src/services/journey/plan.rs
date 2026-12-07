//! The plan a goal starts from, before the user's gap edits, and how far its stack is.

use super::{Journey, Journeys};
use crate::domain::graph::SkillGraph;
use crate::domain::stack_plan::StackPlan;
use crate::domain::stack_plan::fit::Have;
use crate::domain::stack_plan::role::with_role;
use crate::domain::{NewGoal, StackDistance, User};
use crate::ports::RepoError;

impl Journeys {
    /// `goal`'s plan: its stack's plan, plus the role's skills for a role goal. A stored stack
    /// the catalog lost is corrupt data.
    pub fn plan(
        &self,
        goal: &NewGoal,
        graph: &SkillGraph,
        have: &Have,
    ) -> Result<StackPlan, RepoError> {
        let plan = self.catalog.plans.get(&goal.stack);
        let plan = plan.ok_or_else(|| RepoError::Corrupt(format!("no plan {}", goal.stack)))?;
        let role = (goal.role.as_ref()).and_then(|title| self.catalog.roles.get(title));
        Ok(role.map_or_else(|| plan.clone(), |role| with_role(plan, role, graph, have)))
    }

    /// How far the journey's goal is from the user's home stack; `None` without one.
    #[must_use]
    pub fn distance(&self, journey: &Journey) -> Option<StackDistance> {
        self.distance_of(&journey.user, &journey.goal.goal.stack)
    }

    /// How far plan `key` is from `user`'s home stack.
    pub(super) fn distance_of(&self, user: &User, key: &str) -> Option<StackDistance> {
        let home = self.catalog.home_chain(user.home_stack.as_deref()?)?;
        self.catalog.distance(&home.row, key)
    }
}
