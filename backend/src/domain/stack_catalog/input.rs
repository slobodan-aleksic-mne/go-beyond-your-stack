//! What the stack catalog is built from: the graph and the seed files, as they are read.

use std::collections::BTreeMap;

use super::{KeywordFile, PlanFile, RoleFile};
use crate::domain::StackDistance;
use crate::domain::graph::Graph;
use crate::domain::skill_content::CodeSnippets;
use crate::domain::stack_plan::language::LanguageGoal;

/// Everything the catalog is built from.
#[derive(Debug, Clone)]
pub struct CatalogInput {
    /// The combined graph.
    pub graph: Graph,
    /// The 16 rows with their graph language by name (`None`: the row's own name).
    pub rows: Vec<(String, Option<String>)>,
    /// How far each row is from the others it lists.
    pub distances: Vec<(String, String, StackDistance)>,
    /// `stack_plans.json`.
    pub plans: PlanFile,
    /// `language_goals.json`, by stack key.
    pub language_goals: BTreeMap<String, LanguageGoal>,
    /// `code_snippets.json`.
    pub snippets: CodeSnippets,
    /// `role_skills.json`.
    pub roles: RoleFile,
    /// `project_keywords.json`.
    pub keywords: KeywordFile,
    /// `job_titles.json`: every title needs its role skills.
    pub job_titles: Vec<String>,
}
