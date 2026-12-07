//! DTOs for `POST /api/v1/onboarding-checks` (route 10): the wizard's draft in, each step's
//! state, the progress and what to offer next out.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::api::dto::home_stack::StackOption;
use crate::api::dto::skill::SkillOption;
use crate::api::dto::user::UserCreateSkill;
use crate::api::dto::user_goal::{GoalType, UserGoalCreate};
use crate::domain::onboarding_check::{Draft, StepCheck, WizardStep};
use crate::domain::{SkillId, UserSkillInput};
use crate::services::onboarding_check::OnboardingView;

/// What the wizard has collected, and the steps the user confirmed.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OnboardingCheckCreate {
    /// The name as typed.
    pub name: String,
    /// The home stack chain; empty for a newcomer.
    #[serde(default)]
    pub home_stack: String,
    /// The skills the user has.
    #[serde(default)]
    pub skills: Vec<UserCreateSkill>,
    /// The goal picked; `null` before one is.
    #[serde(default)]
    pub goal: Option<UserGoalCreate>,
    /// Steps confirmed with Continue or Done; text, so an unknown one is a 422, not a 400.
    #[serde(default)]
    #[ts(as = "Vec<WizardStepId>")]
    pub confirmed: Vec<String>,
    // The draft's `cv` is read by the CV routes (11, 12), not by this check.
}

/// A wizard step's id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum WizardStepId {
    /// The name.
    Name,
    /// The home stack.
    Home,
    /// The skills.
    Skills,
    /// The goal.
    Goal,
}

/// One wizard step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct OnboardingStep {
    /// Which step.
    pub id: WizardStepId,
    /// Valid and confirmed.
    pub done: bool,
    /// The step's one-line summary.
    pub summary: String,
}

/// The draft checked step by step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OnboardingCheck {
    /// The four steps in order.
    pub steps: Vec<OnboardingStep>,
    /// Steps done.
    pub done_count: u32,
    /// The progress bar, 0–100.
    pub percent: u8,
    /// Every step done: the gap can be analysed.
    pub can_analyze: bool,
    /// "Ready. Ana, Python / Django to Elixir / Phoenix."
    pub ready_text: String,
    /// The kind of goal picked; `null` before one is.
    pub goal_type: Option<GoalType>,
    /// One message per invalid field (`years:<skillId>` for a skill's years).
    pub errors: BTreeMap<String, String>,
    /// Skills common for the home stack that the draft lacks.
    pub quick_add: Vec<SkillOption>,
    /// "3 added".
    pub added_text: String,
    /// The goal stacks for the home stack, nearest first.
    pub goal_stacks: Vec<StackOption>,
}

impl OnboardingCheckCreate {
    /// The draft and the confirmed step ids.
    #[must_use]
    pub fn into_parts(self) -> (Draft, Vec<String>) {
        let skills = self.skills.into_iter().map(|s| UserSkillInput {
            skill_id: SkillId(s.skill_id),
            level: s.level,
            years: s.years,
        });
        let draft = Draft {
            name: self.name,
            home_stack: self.home_stack,
            skills: skills.collect(),
            goal: self.goal.map(Into::into),
        };
        (draft, self.confirmed)
    }
}

impl From<WizardStep> for WizardStepId {
    fn from(step: WizardStep) -> Self {
        match step {
            WizardStep::Name => Self::Name,
            WizardStep::Home => Self::Home,
            WizardStep::Skills => Self::Skills,
            WizardStep::Goal => Self::Goal,
        }
    }
}

impl From<StepCheck> for OnboardingStep {
    fn from(s: StepCheck) -> Self {
        Self {
            id: s.step.into(),
            done: s.done,
            summary: s.summary,
        }
    }
}

impl From<OnboardingView> for OnboardingCheck {
    fn from(view: OnboardingView) -> Self {
        let c = view.check;
        Self {
            steps: c.steps.into_iter().map(Into::into).collect(),
            done_count: u32::try_from(c.done_count).unwrap_or(u32::MAX),
            percent: c.percent,
            can_analyze: c.can_analyze,
            ready_text: c.ready_text,
            goal_type: c.goal_type.map(Into::into),
            errors: c.errors.into_map(),
            quick_add: view.quick_add.into_iter().map(Into::into).collect(),
            added_text: c.added_text,
            goal_stacks: view.goal_stacks.into_iter().map(Into::into).collect(),
        }
    }
}
