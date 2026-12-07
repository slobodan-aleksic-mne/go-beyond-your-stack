//! `StackSuggestionService`: stacks for a project description (route 8). One AI call picks up to
//! three from the goal list; when it fails or breaks a rule, the description's words are
//! matched in the skill graph and the result is labelled. Nothing is stored. The wizard asks
//! before the user exists; an existing user's AI assistance switch is honoured (off: the
//! keyword match, as in an outage).

use std::sync::Arc;

use crate::domain::stack_catalog::StackCatalog;
use crate::domain::stack_suggestion::{
    AiStackPicks, StackSuggestions, SuggestionSource, keyword_picks,
};
use crate::domain::validation::{DESCRIPTION_MAX, NAME_MAX};
use crate::domain::{FieldErrors, UserId};
use crate::ports::{LlmClient, UserSettingRepository};
use crate::services::ServiceResult;
use crate::services::prompts;

/// The stack suggestion use case.
#[derive(Debug)]
pub struct StackSuggestionService {
    catalog: Arc<StackCatalog>,
    llm: Arc<dyn LlmClient>,
    settings: Arc<dyn UserSettingRepository>,
}

impl StackSuggestionService {
    /// A service over the catalog, the model and the users' settings.
    #[must_use]
    pub fn new(
        catalog: Arc<StackCatalog>,
        llm: Arc<dyn LlmClient>,
        settings: Arc<dyn UserSettingRepository>,
    ) -> Self {
        Self {
            catalog,
            llm,
            settings,
        }
    }

    /// Up to three goal stacks for `description`, measured from home stack `home` (empty or
    /// unknown: none), for `user` once they exist. 422 for a description not 1–2,000
    /// characters or a home stack over 80; 404 for an unknown user.
    pub async fn create(
        &self,
        description: &str,
        home: &str,
        user: Option<UserId>,
    ) -> ServiceResult<StackSuggestions> {
        let mut errors = FieldErrors::default();
        errors.text("description", description, DESCRIPTION_MAX);
        errors.optional_text("homeStack", Some(home), NAME_MAX);
        errors.finish()?;
        let ai = match user {
            Some(user) => self.settings.get(user).await?.ai_assistance,
            None => true,
        };
        let catalog = &self.catalog;
        let chain = catalog.home_chain(home);
        let row = chain.map_or("", |c| c.row.as_str());
        let choices = catalog.goal_choices(home);
        let reply = if ai {
            let stacks: Vec<(&str, &str)> = (choices.iter())
                .map(|c| (c.value.as_str(), c.label.as_str()))
                .collect();
            let home = chain.map(|c| c.label.as_str());
            let request = prompts::stack_suggestion(description, home, &stacks);
            (self.llm.complete(&request).await)
                .inspect_err(|error| tracing::warn!(%error, "stacks not suggested by the AI"))
                .ok()
        } else {
            None
        };
        let picks = reply
            .and_then(|r| serde_json::from_value::<AiStackPicks>(r).ok())
            .and_then(|p| p.checked(catalog, row, &choices));
        let (source, picks) = match picks {
            Some(picks) => (SuggestionSource::Ai, picks),
            None => (
                SuggestionSource::Fallback,
                keyword_picks(catalog, row, description, &choices),
            ),
        };
        Ok(StackSuggestions::new(source, picks, &choices))
    }
}
