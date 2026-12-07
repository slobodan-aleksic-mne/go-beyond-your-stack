//! `UserCustomSkillDraftService`: the AI's draft for a custom skill (route 26), checked against
//! the skill graph, or the labelled template when AI assistance is off or the AI fails. The
//! draft is stored, so the skill can be added with it; the gap does not change here.

use std::sync::Arc;

use crate::domain::user_custom_skill_draft::{
    AiDraft, CustomDetails, CustomDraft, DraftContext, DraftSource, template,
};
use crate::domain::validation::{DESCRIPTION_MAX, NAME_MAX, one_line};
use crate::domain::{FieldErrors, UserCustomSkillDraftId, UserId};
use crate::ports::LlmClient;
use crate::services::ServiceResult;
use crate::services::journey::{Journey, Journeys};
use crate::services::prompts::{self, DraftFacts};

/// The custom skill draft use case.
#[derive(Debug)]
pub struct UserCustomSkillDraftService {
    journeys: Arc<Journeys>,
    llm: Arc<dyn LlmClient>,
}

/// What the template needs from the open goal: its title, the home stack and the plan's
/// first language step.
#[must_use]
pub fn context(journey: &Journey) -> DraftContext {
    DraftContext {
        target: journey.goal.goal.title.clone(),
        home: journey.user.home_stack.clone(),
        basics: (journey.plan.skills.iter())
            .find(|s| s.tier == 1)
            .map(|s| (s.skill_id, s.name.clone())),
    }
}

impl UserCustomSkillDraftService {
    /// A service over the journeys (drafts included) and the model.
    #[must_use]
    pub fn new(journeys: Arc<Journeys>, llm: Arc<dyn LlmClient>) -> Self {
        Self { journeys, llm }
    }

    /// A stored draft for the skill `name`, needed for `note`; 422 for a name not 1–80
    /// characters or a note over 2,000, 404 without an open goal.
    pub async fn create(&self, user: UserId, name: &str, note: &str) -> ServiceResult<CustomDraft> {
        let mut errors = FieldErrors::default();
        errors.text("name", name, NAME_MAX);
        errors.optional_text("note", Some(note), DESCRIPTION_MAX);
        errors.finish()?;
        let name = one_line(name);
        let journey = self.journeys.open(user).await?;
        let proposed = if self.journeys.settings.get(user).await?.ai_assistance {
            self.ask(&journey, &name, note.trim()).await
        } else {
            None
        };
        let (source, details) = match proposed {
            Some(details) => (DraftSource::Ai, details),
            None => (DraftSource::Fallback, template(&name, &context(&journey))),
        };
        let draft = CustomDraft {
            id: UserCustomSkillDraftId::new(),
            name,
            source,
            details,
        };
        self.journeys.drafts.save(user, &draft).await?;
        Ok(draft)
    }

    /// The AI's draft, checked against the graph; `None` when it failed or broke a rule.
    async fn ask(&self, journey: &Journey, name: &str, note: &str) -> Option<CustomDetails> {
        let plan = (journey.plan.skills.iter().map(|s| s.name.as_str()))
            .chain(journey.profile.iter().map(|s| s.name.as_str()))
            .collect();
        let facts = DraftFacts {
            name,
            note,
            goal: &journey.goal.goal.title,
            home: journey.user.home_stack.as_deref(),
            plan,
        };
        let reply = (self
            .llm
            .complete(&prompts::custom_skill_draft(&facts))
            .await)
            .inspect_err(|error| tracing::warn!(%error, "custom skill draft not written"))
            .ok()?;
        let graph = &journey.graph;
        let checked = serde_json::from_value::<AiDraft>(reply).ok().and_then(|d| {
            let skill = graph.named(name).map(|n| n.id);
            d.checked(graph, skill, |id| {
                journey.have.contains(&id) || journey.plan.skills.iter().any(|s| s.skill_id == id)
            })
        });
        if checked.is_none() {
            tracing::warn!("the AI's custom skill draft broke the rules");
        }
        checked
    }
}
