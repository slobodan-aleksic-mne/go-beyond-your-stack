//! `ProjectSkillService`: the skills suggested when a project goal is saved (a new goal, or a
//! new profile's first one). One AI call, checked against the graph; when the AI is off, fails
//! or breaks a rule, the description's words decide and the suggestions are labelled. It has no
//! route of its own: the goal and user services store what it returns with the goal.

use std::sync::Arc;

use crate::domain::NewGoal;
use crate::domain::graph::{GraphNode, SkillGraph};
use crate::domain::project_skill::{
    AiProjectSkills, GoalStart, ProjectSkill, candidates, keyword_skills,
};
use crate::domain::stack_catalog::{StackCatalog, goal_label};
use crate::domain::stack_plan::fit::Have;
use crate::ports::{LlmClient, SkillRepository};
use crate::services::ServiceResult;
use crate::services::prompts;

/// Suggests a project's skills.
#[derive(Debug)]
pub struct ProjectSkillService {
    catalog: Arc<StackCatalog>,
    skills: Arc<dyn SkillRepository>,
    llm: Arc<dyn LlmClient>,
}

impl ProjectSkillService {
    /// A service over the catalog, the skill graph and the model.
    #[must_use]
    pub fn new(
        catalog: Arc<StackCatalog>,
        skills: Arc<dyn SkillRepository>,
        llm: Arc<dyn LlmClient>,
    ) -> Self {
        Self {
            catalog,
            skills,
            llm,
        }
    }

    /// `goal` ready to store, with suggestions when it is a project; `have` are the user's
    /// skills, and `ai` is their AI assistance switch. Never waits inside a transaction.
    pub async fn start(&self, goal: NewGoal, have: &Have, ai: bool) -> ServiceResult<GoalStart> {
        let plan = self.catalog.plans.get(&goal.stack);
        let (Some(description), Some(plan)) = (goal.description.as_deref(), plan) else {
            return Ok(GoalStart {
                goal,
                suggestions: Some(Vec::new()),
            });
        };
        let graph = SkillGraph::new(self.skills.graph(None).await?);
        let open = candidates(&graph, plan, have);
        let proposed = if ai {
            let stack = goal_label(&self.catalog.plans, &goal.stack);
            self.ask(description, &stack, &open).await
        } else {
            None
        };
        let suggestions =
            proposed.unwrap_or_else(|| keyword_skills(&self.catalog.keywords, description, &open));
        Ok(GoalStart {
            goal,
            suggestions: Some(suggestions),
        })
    }

    /// The AI's skills; `None` when it failed or broke a rule.
    async fn ask(
        &self,
        description: &str,
        stack: &str,
        open: &[&GraphNode],
    ) -> Option<Vec<ProjectSkill>> {
        let names: Vec<&str> = open.iter().map(|n| n.name.as_str()).collect();
        let request = prompts::project_skill(description, stack, &names);
        let reply = (self.llm.complete(&request).await)
            .inspect_err(|error| tracing::warn!(%error, "project skills not suggested by the AI"))
            .ok()?;
        let reply = serde_json::from_value::<AiProjectSkills>(reply).ok();
        reply.and_then(|r| r.checked(open))
    }
}
