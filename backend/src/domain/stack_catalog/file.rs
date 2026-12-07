//! `seed/stack_plans.json` as read: the stack skills the graph lacks and the hand-written plans.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::domain::SkillKind;
use crate::domain::stack_plan::StackPlan;

/// A language or framework the graph lacks (`stackSkills` in `stack_plans.json`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct StackSkillRow {
    /// "Axum".
    pub name: String,
    /// `language` or `skill`.
    pub kind: SkillKind,
    /// Its parent by name ("Rust").
    pub parent: Option<String>,
}

/// `seed/stack_plans.json`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanFile {
    /// The languages and frameworks the graph lacks.
    pub stack_skills: Vec<StackSkillRow>,
    /// The hand-written plans by key.
    pub plans: BTreeMap<String, StackPlan>,
}
