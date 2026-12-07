//! A hand-written stack plan from `seed/stack_plans.json`: the skills to learn for a stack, in
//! tiers, with prerequisites, hours, carry-over notes from the user's home skills, an exercise
//! and curated resources per skill, and a capstone.

use serde::Deserialize;
use uuid::Uuid;

use crate::domain::SkillId;

/// The fixed namespace for plan skill ids. Never change it: stored paths depend on it.
const PLAN_NAMESPACE: Uuid = Uuid::from_u128(0x3c1d_7a52_94e0_4b6f_8d2e_5f1a_0b7c_9e43);

/// The id of a plan skill the graph lacks, from `"plan:<stack>:<id>"`: stable across reseeds.
#[must_use]
pub fn plan_skill_id(stack: &str, id: &str) -> SkillId {
    SkillId(Uuid::new_v5(
        &PLAN_NAMESPACE,
        format!("plan:{stack}:{id}").as_bytes(),
    ))
}

/// A code sample in a carry-over note.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CodeSample {
    /// "Django ORM".
    pub label: String,
    /// The fixed snippet (never written by the model).
    pub code: String,
}

/// The same small task in a home skill and in the new one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CodePair {
    /// In the skill the user knows.
    pub from: CodeSample,
    /// In the skill to learn.
    pub to: CodeSample,
}

/// What carries over from a home skill.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Carry {
    /// "Django ORM".
    pub from: String,
    /// "Ecto".
    pub to: String,
    /// What maps over and what is new.
    pub text: String,
}

/// A curated link (video, docs or guide).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Resource {
    /// "video", "docs" or "guide".
    pub kind: String,
    /// Its title.
    pub title: String,
    /// Its address (curated, never invented).
    pub url: String,
}

/// A step's exercise: the prompt and the checklist that unlocks "Mark as done".
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Exercise {
    /// What to build.
    pub prompt: String,
    /// The checks, at most ten.
    pub items: Vec<String>,
}

/// One skill of a plan.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanSkill {
    /// Its id inside the plan ("ecto").
    pub id: String,
    /// "Ecto: schemas, migrations, queries".
    pub name: String,
    /// "Ecto".
    pub short: String,
    /// Its Profile category label ("Data", "Testing").
    pub category: String,
    /// 1 (foundations) or 2 (core).
    pub tier: u8,
    /// Study hours.
    pub hours: u16,
    /// The level the step aims for.
    pub target: u8,
    /// The level a carry-over gives at the start.
    pub base: u8,
    /// Plan ids learned before it.
    pub needs: Vec<String>,
    /// The graph skill a carry-over starts from ("Django").
    pub home: Option<String>,
    /// The carry-over note.
    pub carry: Option<Carry>,
    /// What is truly new.
    pub new_concept: Option<String>,
    /// Why it sits where it does.
    pub why: String,
    /// The transfer note when the home skill is held.
    pub transfer: String,
    /// The note without a home skill.
    pub template: String,
    /// The code comparison.
    pub code: Option<CodePair>,
    /// The exercise.
    pub exercise: Exercise,
    /// Curated links.
    pub resources: Vec<Resource>,
    /// The graph skill it is, when the graph has it ("TypeScript").
    pub graph: Option<String>,
}

/// A skill the user can add to the plan's gap.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PlanExtra {
    /// Its id inside the plan.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Study hours.
    pub hours: u16,
    /// One curated link.
    pub resource: Option<Resource>,
    /// The graph skill it is, when the graph has it.
    pub graph: Option<String>,
}

/// The plan's last step: one project that uses every core skill.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Capstone {
    /// Its id inside the plan.
    pub id: String,
    /// "Build the Phoenix API".
    pub name: String,
    /// Why it is there.
    pub why: String,
    /// What to ship.
    pub exercise: String,
    /// The checks.
    pub items: Vec<String>,
    /// Curated links.
    pub resources: Vec<Resource>,
}

/// The badge for the one truly new idea.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PlanBadge {
    /// Its id.
    pub id: String,
    /// "Into the BEAM".
    pub title: String,
    /// How it is earned.
    pub description: String,
}

/// A hand-written plan, as `seed/stack_plans.json` holds it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StackPlan {
    /// "Elixir / Phoenix".
    pub title: String,
    /// "Phoenix".
    pub target: String,
    /// How far it is from a Python / Django home ("far").
    pub tier: String,
    /// The head start a Python / Django home gets, in percent.
    pub head_start: u8,
    /// The badge for the new idea.
    pub badge_new: PlanBadge,
    /// The last step.
    pub capstone: Capstone,
    /// The skills in plan order.
    pub skills: Vec<PlanSkill>,
    /// Skills the user can add.
    #[serde(default)]
    pub extras: Vec<PlanExtra>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_ids_are_stable_per_stack() {
        assert_eq!(
            plan_skill_id("rust", "cargo"),
            plan_skill_id("rust", "cargo")
        );
        assert_ne!(
            plan_skill_id("rust", "capstone"),
            plan_skill_id("elixir", "capstone")
        );
        assert_eq!(plan_skill_id("rust", "cargo").0.get_version_num(), 5);
    }

    #[test]
    fn the_seed_plans_read() {
        #[derive(Deserialize)]
        struct File {
            plans: std::collections::BTreeMap<String, StackPlan>,
        }
        let file: File = serde_json::from_str(include_str!("../../seed/stack_plans.json")).unwrap();
        let elixir = &file.plans["elixir"];
        assert_eq!(
            (elixir.title.as_str(), elixir.skills.len()),
            ("Elixir / Phoenix", 8)
        );
        let ecto = &elixir.skills[2];
        assert_eq!((ecto.home.as_deref(), ecto.base), (Some("Django"), 1));
        assert_eq!(
            file.plans["node"].skills[0].graph.as_deref(),
            Some("TypeScript")
        );
        assert_eq!(file.plans.len(), 9);
    }
}
