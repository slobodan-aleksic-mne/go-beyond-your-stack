//! One goal as the user sees it now: the plan as edited and fitted, its steps, how far the
//! path got and its versions.

use crate::domain::graph::SkillGraph;
use crate::domain::project_skill::ProjectSkill;
use crate::domain::skill_completion::{GoalFinish, finished_project};
use crate::domain::stack_catalog::{StackCatalog, goal_label};
use crate::domain::stack_plan::{StackPlan, Trail};
use crate::domain::user_gap_item::GapState;
use crate::views::user_goal::HomeStackOffer;
use std::collections::HashMap;

use crate::domain::stack_plan::edits::{GapEdit, GapEdits, edited};
use crate::domain::stack_plan::fit::Have;
use crate::domain::stack_plan::states::{StepState, states_of};
use crate::domain::stack_plan::steps::steps_of;
use crate::domain::{SkillId, StackDistance, StudyTime, User, UserGoal, UserPath, UserSkill};

/// One goal as the user sees it now.
#[derive(Debug, Clone)]
pub struct Journey {
    /// The user.
    pub user: User,
    /// The goal.
    pub goal: UserGoal,
    /// The catalog's plan for the goal.
    pub base: StackPlan,
    /// How far the goal is from the home stack.
    pub tier: Option<StackDistance>,
    /// The highest level reached per skill.
    pub reached: HashMap<SkillId, u8>,
    /// The plan with the gap's edits, fitted to what the user knows.
    pub plan: StackPlan,
    /// The path steps of `plan`, the finished ones first.
    pub trail: Trail,
    /// The current step has exercise items ticked.
    pub started: bool,
    /// The path versions, oldest first (none before the path is built).
    pub versions: Vec<UserPath>,
    /// The gap's edits.
    pub edits: GapEdits,
    /// The skills suggested for a project goal, with their review.
    pub suggestions: Vec<ProjectSkill>,
    /// What the user knows before this goal: profile skills and other finished goals' skills.
    pub have: Have,
    /// The profile.
    pub profile: Vec<UserSkill>,
    /// The user's AI assistance switch.
    pub ai: bool,
    /// Study time a week.
    pub per_week: StudyTime,
    /// Every stored skill.
    pub graph: SkillGraph,
}

impl Journey {
    /// A path version exists.
    #[must_use]
    pub fn is_built(&self) -> bool {
        !self.versions.is_empty()
    }

    /// The gap's steps and what may change them.
    #[must_use]
    pub fn gap_state(&self) -> GapState<'_> {
        GapState {
            trail: &self.trail,
            built: self.is_built(),
            have: &self.have,
            version: self.version(),
        }
    }

    /// The latest version's number (0 before the path is built).
    #[must_use]
    pub fn version(&self) -> u32 {
        self.versions.last().map_or(0, |v| v.number)
    }

    /// The steps the plan would have after `changes` to the gap. Finished ones stay finished, and
    /// a step done on another goal's path counts once nothing open is left before it.
    #[must_use]
    pub fn trail_after(&self, changes: &[GapEdit]) -> Trail {
        let mut edits = self.edits.clone();
        for change in changes {
            edits.apply(change);
        }
        let tier = self.tier.map(StackDistance::as_str);
        let plan = edited(&self.base, &self.have, &edits, &self.graph, tier);
        Trail::reached(steps_of(&plan), &self.reached)
    }

    /// The goal's end in `year`, when every step of `after` is done.
    #[must_use]
    pub fn finish(&self, after: &Trail, year: u16) -> Option<GoalFinish> {
        after.is_complete().then(|| GoalFinish {
            goal: self.goal.id,
            project: finished_project(&self.goal.goal, after.all(), year),
        })
    }

    /// The steps' states as the gap and path show them. Steps finished on another goal's path
    /// are done here too, also before this path is built.
    #[must_use]
    pub fn states(&self) -> Vec<StepState> {
        states_of(&self.trail, self.started && self.is_built())
    }

    /// Every step is done.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.is_built() && self.trail.is_complete()
    }

    /// The finished goal's stack as a home stack, for a profile without one.
    #[must_use]
    pub fn home_stack_offer(&self, catalog: &StackCatalog) -> Option<HomeStackOffer> {
        if !self.is_finished() || self.user.home_stack.is_some() {
            return None;
        }
        // The finished chain ("Rust / Axum", or "Rust" for the language alone) is a home stack.
        let label = goal_label(&catalog.plans, &self.goal.goal.stack);
        (catalog.home_chain(&label)).map(|chain| HomeStackOffer::new(&chain.label))
    }
}
