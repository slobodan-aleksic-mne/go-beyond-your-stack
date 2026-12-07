//! The LLM adapters: providers that turn a request into the model's text, and the resilient
//! wrapper that is the only `LlmClient` services get.

pub mod failing;
pub mod fake;
pub mod json;
pub mod openai;
pub mod resilient;

use async_trait::async_trait;

use crate::ports::{LlmError, LlmRequest};

pub use failing::FailingProvider;
pub use fake::FakeProvider;
pub use openai::OpenAiCompatibleProvider;
pub use resilient::{Limits, ResilientLlm};

/// A model provider: one attempt, the reply's raw text.
#[async_trait]
pub trait Provider: Send + Sync + std::fmt::Debug {
    /// Sends `request` once.
    async fn send(&self, request: &LlmRequest) -> Result<String, LlmError>;
}
