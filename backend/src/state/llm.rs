//! Chooses the LLM adapter: the provider `LLM_PROVIDER` names, always inside `ResilientLlm`.

use std::sync::Arc;

use crate::config::{LlmConfig, LlmProvider};
use crate::llm::{FailingProvider, FakeProvider, Limits, OpenAiCompatibleProvider, ResilientLlm};
use crate::ports::LlmClient;

/// The client every AI spot calls.
#[must_use]
pub fn llm_client(config: &LlmConfig) -> Arc<dyn LlmClient> {
    let limits = Limits::default();
    match config.provider {
        LlmProvider::Real => Arc::new(ResilientLlm::new(
            OpenAiCompatibleProvider::new(config),
            limits,
        )),
        LlmProvider::Fake => Arc::new(ResilientLlm::new(FakeProvider, limits)),
        LlmProvider::Failing => Arc::new(ResilientLlm::new(FailingProvider, limits)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Secret;

    #[test]
    fn each_provider_is_wrapped() {
        let config = |provider| LlmConfig {
            provider,
            base_url: "https://api.anthropic.com/v1/".into(),
            model: "claude-haiku-5-5".into(),
            api_key: Secret::new("k"),
        };
        let name = |p| format!("{:?}", llm_client(&config(p)));
        assert!(name(LlmProvider::Real).contains("OpenAiCompatibleProvider"));
        assert!(
            !name(LlmProvider::Real).contains("\"k\""),
            "the key never shows"
        );
        assert!(name(LlmProvider::Fake).contains("FakeProvider"));
        assert!(name(LlmProvider::Failing).contains("FailingProvider"));
    }
}
