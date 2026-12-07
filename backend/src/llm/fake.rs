//! `FakeProvider`: fixed, valid replies per task, fenced like a chatty model's, for tests and
//! for running without a provider (`LLM_PROVIDER=fake`).

use async_trait::async_trait;

use super::Provider;
use crate::ports::{LlmError, LlmRequest, LlmTask};

/// A provider with one fixed reply per task.
#[derive(Debug, Clone, Copy, Default)]
pub struct FakeProvider;

/// The reply for `task`.
fn reply(task: LlmTask) -> &'static str {
    match task {
        LlmTask::StepContent => {
            r#"{"transfer": "You already know the idea from your stack; here it has a new shape. Start from what maps over, then learn what is new.",
"lesson": [
 {"title": "What it is", "text": "The core idea in plain words, tied to what you know."},
 {"title": "How it maps", "text": "What carries over from your stack and what changes."},
 {"title": "Try it", "text": "A small task to do before the exercise."}
]}"#
        }
        LlmTask::Explanation => {
            r#"{"text": "Think of it as the version you know, with one difference: the new stack makes it explicit."}"#
        }
        LlmTask::Quiz => {
            r#"{"questions": [
 {"level": 1, "question": "What is it for?", "options": ["Its main job", "Styling pages", "Sending email"], "answer": 0, "explanation": "It is what the skill is for."},
 {"level": 2, "question": "Which is the usual first step?", "options": ["Delete the project", "Set it up", "Rewrite the app", "Skip tests"], "answer": 1, "explanation": "Setup comes before anything else."},
 {"level": 3, "question": "What does it give you over doing it by hand?", "options": ["Nothing", "Slower builds", "Less repeated code"], "answer": 2, "explanation": "It removes repeated code."},
 {"level": 4, "question": "Where does it usually go wrong?", "options": ["Edge cases it hides", "Never", "Only on Fridays"], "answer": 0, "explanation": "What it hides is where bugs hide."},
 {"level": 5, "question": "When would an expert not use it?", "options": ["Always", "When its trade-offs outweigh the gain", "Never", "Only in tests"], "answer": 1, "explanation": "Every tool has a cost."}
]}"#
        }
        LlmTask::ProjectSkills => {
            r#"{"skills": [{"name": "Redis", "reason": "It keeps what changes every second close at hand."},
{"name": "JWT", "reason": "Users have to sign in before they see their own data."}]}"#
        }
        LlmTask::CustomSkillDraft => {
            r#"{"description": "A library that fits your goal's stack; learn the part your project needs.",
"prerequisites": [{"name": "Elixir", "reason": "It is written in the language, so the basics come first."}],
"hours": 5,
"transferNote": "Start from the part that matches what you already do in your home stack, then learn where it differs.",
"checklist": ["Set it up in your project", "Build one small feature with it", "Write one test that covers it"]}"#
        }
        LlmTask::StackSuggestion => {
            r#"{"stacks": [{"stackId": "elixir", "reason": "Phoenix LiveView fits a real-time app with many open connections."},
{"stackId": "Go", "reason": "Small, fast services with simple concurrency."}]}"#
        }
    }
}

#[async_trait]
impl Provider for FakeProvider {
    async fn send(&self, request: &LlmRequest) -> Result<String, LlmError> {
        Ok(format!(
            "Here it is:\n```json\n{}\n```",
            reply(request.task)
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::llm::json::extract_json;

    #[tokio::test]
    async fn every_task_has_a_reply_that_parses() {
        for task in [
            LlmTask::StepContent,
            LlmTask::Explanation,
            LlmTask::Quiz,
            LlmTask::ProjectSkills,
            LlmTask::CustomSkillDraft,
            LlmTask::StackSuggestion,
        ] {
            let request = LlmRequest {
                task,
                system: String::new(),
                user: String::new(),
                max_tokens: 1,
            };
            let text = FakeProvider.send(&request).await.unwrap();
            assert!(extract_json(&text).is_some(), "{}", task.as_str());
        }
    }
}
