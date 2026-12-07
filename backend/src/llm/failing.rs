//! `FailingProvider`: every call fails, as in an outage, so each AI spot shows its labelled
//! fallback (`LLM_PROVIDER=failing`).

use async_trait::async_trait;

use super::Provider;
use crate::ports::{LlmError, LlmRequest};

/// A provider that never answers.
#[derive(Debug, Clone, Copy, Default)]
pub struct FailingProvider;

#[async_trait]
impl Provider for FailingProvider {
    async fn send(&self, _request: &LlmRequest) -> Result<String, LlmError> {
        Err(LlmError::Unavailable("simulated outage".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::LlmTask;

    #[tokio::test]
    async fn it_never_answers() {
        let request = LlmRequest {
            task: LlmTask::Explanation,
            system: String::new(),
            user: String::new(),
            max_tokens: 1,
        };
        assert!(matches!(
            FailingProvider.send(&request).await,
            Err(LlmError::Unavailable(_))
        ));
    }
}
