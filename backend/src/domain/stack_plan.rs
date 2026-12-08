//! A hand-written stack plan from `seed/stack_plans.json`: the skills to learn for a stack, in
//! tiers, with prerequisites, hours, carry-over notes from the user's home skills, an exercise
//! and curated resources per skill, and a capstone.

use serde::Deserialize;
use uuid::Uuid;

use crate::domain::SkillId;

mod added;
pub mod content;
pub mod edits;
pub mod fit;
pub mod from_graph;
pub(crate) mod graph_step;
pub mod language;
pub mod owned;
pub mod role;
pub mod states;
pub mod steps;
pub mod trail;
pub mod why;

pub use trail::Trail;

pub use content::{
    Capstone, Carry, CodePair, CodeSample, Exercise, KnownSkill, PlanBadge, PlanExtra, Resource,
};

/// The fixed namespace for plan skill ids. Never change it: stored paths depend on it.
const PLAN_NAMESPACE: Uuid = Uuid::from_u128(0x3c1d_7a52_94e0_4b6f_8d2e_5f1a_0b7c_9e43);

/// A plan skill's id before the catalog resolves it (never stored).
#[must_use]
pub fn unresolved() -> SkillId {
    SkillId(Uuid::nil())
}

/// The id of a plan skill the graph lacks, from `"plan:<stack>:<id>"`: stable across reseeds.
#[must_use]
pub fn plan_skill_id(stack: &str, id: &str) -> SkillId {
    SkillId(Uuid::new_v5(
        &PLAN_NAMESPACE,
        format!("plan:{stack}:{id}").as_bytes(),
    ))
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
    /// The stored skill it is, by name ("TypeScript", "Rust"); otherwise a plan skill.
    pub skill: Option<String>,
    /// The stored skill it is, set by the catalog.
    #[serde(skip_deserializing, default = "unresolved")]
    pub skill_id: SkillId,
    /// The stored skill `home` names, set by the catalog.
    #[serde(skip)]
    pub home_id: Option<SkillId>,
    /// Prerequisites that left the plan because the user has them (the tree still links them).
    #[serde(skip)]
    pub known_needs: Vec<String>,
    /// Added by the user on the gap page.
    #[serde(skip)]
    pub added: bool,
    /// Added after the path was finished: its step follows the capstone.
    #[serde(skip)]
    pub after_capstone: bool,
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
    /// Built from the skill graph, not hand-written: no carry-over, head start from skills held.
    #[serde(skip)]
    pub from_graph: bool,
    /// Plan skills left out because the user has them ("Already learned" in the tree).
    #[serde(skip)]
    pub known: Vec<KnownSkill>,
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::domain::graph::Category;

    /// A plan step `id` needing `needs`.
    pub(crate) fn skill(id: &str, needs: &[&str]) -> PlanSkill {
        let mut skill = graph_step::step(id, plan_skill_id("test", id), id, Category::Tooling);
        skill.needs = needs.iter().map(|n| (*n).to_owned()).collect();
        skill
    }

    /// A plan of `skills` with a capstone.
    pub(crate) fn plan(skills: Vec<PlanSkill>) -> StackPlan {
        StackPlan {
            title: "Test / Stack".into(),
            target: "Stack".into(),
            tier: "far".into(),
            head_start: 40,
            badge_new: PlanBadge {
                id: "new".into(),
                title: "New".into(),
                description: "Finish it".into(),
            },
            capstone: Capstone {
                id: "capstone".into(),
                name: "Build it".into(),
                why: "Together".into(),
                exercise: "Ship it".into(),
                items: vec!["It runs".into()],
                resources: Vec::new(),
                skill_id: plan_skill_id("test", "capstone"),
            },
            skills,
            extras: Vec::new(),
            from_graph: false,
            known: Vec::new(),
        }
    }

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
            file.plans["node"].skills[0].skill.as_deref(),
            Some("TypeScript")
        );
        assert_eq!(file.plans.len(), 9);
    }
}
