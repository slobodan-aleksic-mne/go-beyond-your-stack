//! The LLM port: one call in, the model's JSON reply out. Services only ever see this trait;
//! which provider answers (or none) is chosen in `state.rs`.

use async_trait::async_trait;

/// Which AI spot a request is for: logged instead of the prompt, and how the fake client
/// knows which fixed reply to give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LlmTask {
    /// A step's notes: transfer note and lesson.
    StepContent,
    /// One "explain more" answer.
    Explanation,
    /// The five-question level quiz.
    Quiz,
    /// Skills for a project goal.
    ProjectSkills,
    /// A custom skill's draft.
    CustomSkillDraft,
    /// Stacks for a project description.
    StackSuggestion,
}

impl LlmTask {
    /// Its name in logs.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::StepContent => "step_content",
            Self::Explanation => "explanation",
            Self::Quiz => "quiz",
            Self::ProjectSkills => "project_skills",
            Self::CustomSkillDraft => "custom_skill_draft",
            Self::StackSuggestion => "stack_suggestion",
        }
    }
}

/// One request: instructions, the delimited user part, and a cap on the reply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlmRequest {
    /// What the request is for.
    pub task: LlmTask,
    /// The instructions (never contains user text).
    pub system: String,
    /// The facts, user text delimited and capped (`services::prompts`).
    pub user: String,
    /// The longest answer wanted, in tokens; an adapter adds room for the model to think.
    pub max_tokens: u32,
}

/// Why no usable reply came back. Every one ends in the spot's labelled fallback.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LlmError {
    /// No provider: AI assistance is off or none is configured.
    #[error("AI assistance is off")]
    Off,
    /// Every slot stayed busy for too long.
    #[error("the AI is busy")]
    Busy,
    /// The provider did not answer in time.
    #[error("the AI did not answer in time")]
    Timeout,
    /// The provider failed or could not be reached (worth one retry).
    #[error("the AI is unavailable: {0}")]
    Unavailable(String),
    /// The provider refused the request (a bad key or request; not retried).
    #[error("the AI refused the request: {0}")]
    Rejected(String),
    /// The reply held no JSON, or not the shape asked for.
    #[error("the AI's reply could not be used: {0}")]
    Malformed(String),
}

impl LlmError {
    /// Whether one more attempt may help.
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::Timeout | Self::Unavailable(_) | Self::Malformed(_)
        )
    }
}

/// A model behind any provider.
#[async_trait]
pub trait LlmClient: Send + Sync + std::fmt::Debug {
    /// The reply's JSON, extracted from the model's text and parsed. The service checks its
    /// shape (by deserializing it) and its business rules.
    async fn complete(&self, request: &LlmRequest) -> Result<serde_json::Value, LlmError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_task_logs_its_own_name() {
        let names = [
            LlmTask::StepContent,
            LlmTask::Explanation,
            LlmTask::Quiz,
            LlmTask::ProjectSkills,
            LlmTask::CustomSkillDraft,
            LlmTask::StackSuggestion,
        ]
        .map(LlmTask::as_str);
        assert_eq!(
            names,
            [
                "step_content",
                "explanation",
                "quiz",
                "project_skills",
                "custom_skill_draft",
                "stack_suggestion"
            ]
        );
    }
}
