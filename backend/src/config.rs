//! Typed configuration from the environment. Fails fast with a clear message.

use std::{env, path::PathBuf};

/// Which LLM adapter to build (`LLM_PROVIDER`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LlmProvider {
    Real,
    Fake,
    Failing,
}

#[derive(Debug, Clone)]
pub struct LlmConfig {
    pub provider: LlmProvider,
    pub base_url: String,
    pub model: String,
    pub api_key: String,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub static_dir: PathBuf,
    pub seed_dir: PathBuf,
    pub llm: LlmConfig,
    /// Only the Vite dev origin, and only when set (`CORS_ORIGIN`).
    pub cors_origin: Option<String>,
    /// Enables the AI on/off switch route (`DEMO_SWITCHES=true`).
    pub demo_switches: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("missing environment variable {0}")]
    Missing(&'static str),
    #[error("invalid value for {name}: {reason}")]
    Invalid { name: &'static str, reason: String },
}

fn required(name: &'static str) -> Result<String, ConfigError> {
    env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .ok_or(ConfigError::Missing(name))
}

fn optional(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.trim().is_empty())
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let port = optional("PORT").map_or(Ok(8080), |value| {
            value.parse().map_err(|_| ConfigError::Invalid {
                name: "PORT",
                reason: format!("{value} is not a port number"),
            })
        })?;
        Ok(Self {
            database_url: required("DATABASE_URL")?,
            port,
            static_dir: optional("STATIC_DIR")
                .unwrap_or_else(|| "../frontend/dist".into())
                .into(),
            seed_dir: optional("SEED_DIR").unwrap_or_else(|| "seed".into()).into(),
            llm: LlmConfig::from_env()?,
            cors_origin: optional("CORS_ORIGIN"),
            demo_switches: optional("DEMO_SWITCHES").is_none_or(|value| value == "true"),
        })
    }
}

impl LlmConfig {
    fn from_env() -> Result<Self, ConfigError> {
        let provider = match optional("LLM_PROVIDER").as_deref().unwrap_or("fake") {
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
        let get = |name: &'static str| match provider {
            LlmProvider::Real => required(name),
            _ => Ok(optional(name).unwrap_or_default()),
        };
        Ok(Self {
            provider,
            base_url: get("LLM_BASE_URL")?,
            model: get("LLM_MODEL")?,
            api_key: get("LLM_API_KEY")?,
        })
    }
}
