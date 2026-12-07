//! The stack catalog, built once from the seed files: every stored skill (graph, stack and plan
//! skills), the home stack rows and their distances, the chains, and a plan for every goal
//! stack: hand-written ("rust"), its language alone ("rust-lang"), or built from the graph
//! ("g-python-django").

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::domain::graph::{GraphNode, SkillGraph};
use crate::domain::project_skill::ProjectKeyword;
use crate::domain::skill_content::CodeSnippets;
use crate::domain::stack_plan::role::RoleSkill;
use crate::domain::stack_plan::{StackPlan, from_graph::graph_plan};
use crate::domain::{SkillSource, StackDistance};

pub mod chain;
pub mod choice;
mod distance;
pub mod file;
pub mod goal;
pub mod home;
mod input;
mod keyword;
mod resolve;
mod role;

pub use chain::{StackChain, StackRow, chain_children, chains, graph_key};
pub use choice::{HomeStackCard, StackChoice};
pub use file::{PlanFile, StackSkillRow};
pub use input::CatalogInput;
pub use keyword::{KeywordFile, KeywordRow};
pub use role::{RoleFile, RoleNeed, RoleStep};

/// The suffix of a language-only goal: "rust" → "rust-lang".
pub const LANG_SUFFIX: &str = "-lang";

/// Seed files that do not fit together.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("stack catalog: {0}")]
pub struct CatalogError(pub String);

/// The built catalog.
#[derive(Debug, Clone, Default)]
pub struct StackCatalog {
    /// Every skill to store: graph, stack and plan skills.
    pub nodes: Vec<GraphNode>,
    /// The 16 rows in `STACK_TIERS.md` order.
    pub rows: Vec<StackRow>,
    /// Distance from a row to another row.
    pub distances: HashMap<(String, String), StackDistance>,
    /// Every home and goal chain.
    pub chains: Vec<StackChain>,
    /// Every goal's plan by key.
    pub plans: BTreeMap<String, StackPlan>,
    /// The goal picker's text for a language-only goal, by its key ("rust-lang").
    pub descriptions: BTreeMap<String, String>,
    /// The fixed code comparisons.
    pub snippets: CodeSnippets,
    /// What each job title adds to its stack's plan.
    pub roles: BTreeMap<String, Vec<RoleSkill>>,
    /// The words that point a project at a skill, for the fallback.
    pub keywords: Vec<ProjectKeyword>,
}

impl StackCatalog {
    /// Builds the catalog; unknown names or two skills with one name are an error.
    pub fn new(input: CatalogInput) -> Result<Self, CatalogError> {
        let mut nodes = resolve::graph_nodes(&input.graph);
        resolve::stack_nodes(&mut nodes, &input.plans.stack_skills)?;
        let graph = SkillGraph::new(nodes.clone());
        let rows = input
            .rows
            .iter()
            .map(|(row, language)| {
                let name = language.as_deref().unwrap_or(row);
                let node = graph.named(name).ok_or_else(|| unknown(name))?;
                Ok(StackRow {
                    name: row.clone(),
                    language: node.id,
                })
            })
            .collect::<Result<Vec<_>, CatalogError>>()?;
        let roles = role::roles(&graph, &input.roles, &input.job_titles)?;
        let keywords = keyword::keywords(&graph, input.keywords)?;
        let chains = chains(&graph, &rows);
        let mut plans = BTreeMap::new();
        let mut descriptions = BTreeMap::new();
        for (key, plan) in input.plans.plans {
            let plan = resolve::hand_plan(&mut nodes, &graph, &key, plan)?;
            if let Some(goal) = input.language_goals.get(&key) {
                let lang_key = format!("{key}{LANG_SUFFIX}");
                let lang = resolve::language(&mut nodes, &key, &plan, goal);
                descriptions.insert(lang_key.clone(), goal.description.clone());
                plans.insert(lang_key, lang);
            }
            plans.insert(key, plan);
        }
        let hand: HashSet<String> = plans.keys().map(|k| goal_label(&plans, k)).collect();
        for chain in chains.iter().filter(|c| !hand.contains(&c.label)) {
            let plan = graph_plan(&graph, chain);
            resolve::push_plan_nodes(&mut nodes, &plan);
            plans.insert(graph_key(&chain.label), plan);
        }
        resolve::unique_names(&nodes)?;
        let distances = input
            .distances
            .into_iter()
            .map(|(from, to, d)| ((from, to), d))
            .collect();
        Ok(Self {
            nodes,
            rows,
            distances,
            chains,
            plans,
            descriptions,
            snippets: input.snippets,
            roles,
            keywords,
        })
    }

    /// The stored skills the seed adds to the graph (stack and plan skills).
    pub fn added_nodes(&self) -> impl Iterator<Item = &GraphNode> {
        self.nodes.iter().filter(|n| n.source != SkillSource::Graph)
    }
}

/// A name the catalog needs but no skill has.
fn unknown(name: &str) -> CatalogError {
    CatalogError(format!("unknown skill {name}"))
}

/// A goal stack's name: "Rust / Axum" for a stack with a language goal, else its title.
#[must_use]
pub fn goal_label(plans: &BTreeMap<String, StackPlan>, key: &str) -> String {
    let Some(plan) = plans.get(key) else {
        return String::new();
    };
    match plans.get(&format!("{key}{LANG_SUFFIX}")) {
        Some(lang) => format!("{} / {}", lang.title, plan.target),
        None => plan.title.clone(),
    }
}
