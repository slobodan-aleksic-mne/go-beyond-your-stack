//! The LLM client's settings: which adapter to build and, for the real one, its endpoint.

use super::{ConfigError, Lookup, Secret, optional, required};

/// Which LLM adapter to build (`LLM_PROVIDER`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LlmProvider {
    /// The OpenAI-compatible client at `LLM_BASE_URL`.
    Real,
    /// Fixed, valid answers: the demo and tests without a provider.
    Fake,
    /// Every call fails: shows each AI spot's labelled fallback.
    Failing,
}

/// The LLM client's settings (`LLM_*`). The key is only ever sent to the provider, never logged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlmConfig {
    /// Which client to build.
    pub provider: LlmProvider,
    /// The provider's base URL (real only).
    pub base_url: String,
    /// The model name (real only).
    pub model: String,
    /// The API key (real only).
    pub api_key: Secret,
}

impl LlmConfig {
    /// The LLM settings; only the real provider requires its endpoint.
    pub(super) fn from_lookup(get: Lookup) -> Result<Self, ConfigError> {
        let provider = match optional(get, "LLM_PROVIDER").as_deref().unwrap_or("fake") {
            "real" => LlmProvider::Real,
            "fake" => LlmProvider::Fake,
            "failing" => LlmProvider::Failing,
            other => {
                return Err(ConfigError::Invalid {
                    name: "LLM_PROVIDER",
                    reason: format!("{other} is not one of real, fake, failing"),
                });
            }
        };
        // Only the real client needs its endpoint; the others ignore these.
        let setting = |name: &'static str| match provider {
            LlmProvider::Real => required(get, name),
            LlmProvider::Fake | LlmProvider::Failing => Ok(optional(get, name).unwrap_or_default()),
        };
        Ok(Self {
            provider,
            base_url: setting("LLM_BASE_URL")?,
            model: setting("LLM_MODEL")?,
            api_key: Secret::new(setting("LLM_API_KEY")?),
        })
    }
}
