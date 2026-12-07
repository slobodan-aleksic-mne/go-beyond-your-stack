//! What an AI prompt says about a step, and the cache key its answer is kept under. Answers
//! are shared by everyone with the same home chain, so a prompt names only that chain:
//! nothing one user typed reaches another user's cached text.

use crate::domain::SkillId;
use crate::domain::stack_catalog::StackCatalog;
use crate::domain::stack_plan::steps::Step;
use crate::ports::ContentKey;
use crate::services::journey::Journey;
use crate::services::prompts::StepFacts;

/// A step, ready to ask the AI about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepAsk {
    /// Where the answer is cached: skill, target level and home chain.
    pub key: ContentKey,
    /// The skill's name.
    pub skill: String,
    /// The step's target level.
    pub target: u8,
    /// "Elixir / Phoenix".
    pub goal: String,
    /// The home language, if any.
    pub home: Option<String>,
    /// The home chain, root first.
    pub chain: Vec<String>,
    /// Why the step is on the path.
    pub why: String,
    /// Its exercise.
    pub exercise: String,
}

impl StepAsk {
    /// `step` of `journey`'s path, with the home chain from `catalog`.
    #[must_use]
    pub fn of(journey: &Journey, step: &Step, catalog: &StackCatalog) -> Self {
        let home_stack = journey.user.home_stack.as_deref();
        let chain = (home_stack.and_then(|h| catalog.home_chain(h)))
            .map(|c| c.names.clone())
            .unwrap_or_default();
        let (why, exercise) = match &step.skill {
            Some(s) => (s.why.clone(), s.exercise.prompt.clone()),
            None => (
                journey.plan.capstone.why.clone(),
                journey.plan.capstone.exercise.clone(),
            ),
        };
        let skill = step.skill_id;
        Self {
            key: ContentKey {
                skill,
                target: step.target,
                home: chain.join(" / "),
            },
            skill: name_of(journey, skill, step),
            target: step.target,
            goal: journey.plan.target.clone(),
            home: chain.first().cloned(),
            chain,
            why,
            exercise,
        }
    }

    /// The facts, as the prompts take them.
    #[must_use]
    pub fn facts(&self) -> StepFacts<'_> {
        StepFacts {
            skill: &self.skill,
            target: self.target,
            goal: &self.goal,
            home: self.home.as_deref(),
            known: self.chain.iter().map(String::as_str).collect(),
            why: &self.why,
            exercise: &self.exercise,
        }
    }
}

/// The graph's name for `skill`, else the step's short name.
fn name_of(journey: &Journey, skill: SkillId, step: &Step) -> String {
    (journey.graph.get(skill))
        .map_or(step.short.as_str(), |n| n.name.as_str())
        .to_owned()
}
