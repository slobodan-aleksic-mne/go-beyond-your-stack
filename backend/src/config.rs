//! Typed configuration from the environment. Fails fast with a clear message.

use std::{env, path::PathBuf};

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

#[derive(Debug, Clone, PartialEq, Eq)]
/// The LLM client's settings (`LLM_*`). The key is only ever sent to the provider, never logged.
pub struct LlmConfig {
    /// Which client to build.
    pub provider: LlmProvider,
    /// The provider's base URL (real only).
    pub base_url: String,
    /// The model name (real only).
    pub model: String,
    /// The API key (real only).
    pub api_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Everything the server reads from its environment at startup.
pub struct Config {
    /// Postgres connection string (`DATABASE_URL`, required).
    pub database_url: String,
    /// Port to listen on (`PORT`, default 8080).
    pub port: u16,
    /// The built React client (`STATIC_DIR`).
    pub static_dir: PathBuf,
    /// The seed files (`SEED_DIR`).
    pub seed_dir: PathBuf,
    /// The LLM client's settings.
    pub llm: LlmConfig,
    /// Only the Vite dev origin, and only when set (`CORS_ORIGIN`).
    pub cors_origin: Option<String>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
/// A missing or unusable variable; the server stops before it starts.
pub enum ConfigError {
    #[error("missing environment variable {0}")]
    /// A required variable is not set.
    Missing(&'static str),
    #[error("invalid value for {name}: {reason}")]
    /// A variable is set to something unusable.
    Invalid {
        /// The variable.
        name: &'static str,
        /// What is wrong with its value (never the value of a secret).
        reason: String,
    },
}

/// A source of variables: the process environment, or a map in tests.
type Lookup<'a> = &'a dyn Fn(&str) -> Option<String>;

/// Reads one variable; blank counts as unset.
fn optional(get: Lookup, name: &str) -> Option<String> {
    get(name).filter(|value| !value.trim().is_empty())
}

/// Reads a variable that must be set.
fn required(get: Lookup, name: &'static str) -> Result<String, ConfigError> {
    optional(get, name).ok_or(ConfigError::Missing(name))
}

impl Config {
    /// The configuration of this process.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(&|name| env::var(name).ok())
    }

    /// The configuration from any source of variables (tests pass a map).
    pub fn from_lookup(get: Lookup) -> Result<Self, ConfigError> {
        let port = optional(get, "PORT").map_or(Ok(8080), |value| {
            value.parse().map_err(|_| ConfigError::Invalid {
                name: "PORT",
                reason: format!("{value} is not a port number"),
            })
        })?;
        let path = |name, default: &str| optional(get, name).unwrap_or_else(|| default.into());
        Ok(Self {
            database_url: required(get, "DATABASE_URL")?,
            port,
            static_dir: path("STATIC_DIR", "../frontend/dist").into(),
            seed_dir: path("SEED_DIR", "seed").into(),
            llm: LlmConfig::from_lookup(get)?,
            cors_origin: optional(get, "CORS_ORIGIN"),
        })
    }
}

impl LlmConfig {
    /// The LLM settings; only the real provider requires its endpoint.
    fn from_lookup(get: Lookup) -> Result<Self, ConfigError> {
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
            api_key: setting("LLM_API_KEY")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn config(vars: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let vars: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        Config::from_lookup(&|name| vars.get(name).cloned())
    }

    const DB: (&str, &str) = ("DATABASE_URL", "postgres://db");

    #[test]
    fn defaults_need_only_the_database() {
        let config = config(&[DB]).unwrap();
        assert_eq!(config.port, 8080);
        assert_eq!(config.static_dir, PathBuf::from("../frontend/dist"));
        assert_eq!(config.seed_dir, PathBuf::from("seed"));
        assert_eq!(config.llm.provider, LlmProvider::Fake);
        assert_eq!(config.cors_origin, None);
    }

    #[test]
    fn every_value_can_be_set() {
        let config = config(&[
            DB,
            ("PORT", "9000"),
            ("STATIC_DIR", "/static"),
            ("SEED_DIR", "/seed"),
            ("CORS_ORIGIN", "http://localhost:5173"),
            ("LLM_PROVIDER", "real"),
            ("LLM_BASE_URL", "https://llm"),
            ("LLM_MODEL", "model"),
            ("LLM_API_KEY", "key"),
        ])
        .unwrap();
        assert_eq!(config.port, 9000);
        assert_eq!(config.static_dir, PathBuf::from("/static"));
        assert_eq!(config.seed_dir, PathBuf::from("/seed"));
        assert_eq!(config.cors_origin.as_deref(), Some("http://localhost:5173"));
        assert_eq!(config.llm.provider, LlmProvider::Real);
        assert_eq!(config.llm.model, "model");
    }

    #[test]
    fn missing_blank_and_invalid_values_fail_with_their_name() {
        assert_eq!(config(&[]), Err(ConfigError::Missing("DATABASE_URL")));
        assert_eq!(
            config(&[("DATABASE_URL", "  ")]),
            Err(ConfigError::Missing("DATABASE_URL"))
        );
        let port = config(&[DB, ("PORT", "http")]).unwrap_err();
        assert!(port.to_string().contains("PORT"));
        let provider = config(&[DB, ("LLM_PROVIDER", "gpt")]).unwrap_err();
        assert!(provider.to_string().contains("real, fake, failing"));
    }

    #[test]
    fn the_real_provider_needs_its_endpoint_and_the_others_do_not() {
        let real = config(&[DB, ("LLM_PROVIDER", "real")]);
        assert_eq!(real, Err(ConfigError::Missing("LLM_BASE_URL")));
        let failing = config(&[DB, ("LLM_PROVIDER", "failing"), ("LLM_MODEL", "m")]).unwrap();
        assert_eq!(
            (failing.llm.provider, failing.llm.model.as_str()),
            (LlmProvider::Failing, "m")
        );
        assert_eq!(failing.llm.api_key, "");
    }

    #[test]
    fn the_process_environment_is_read() {
        // Whatever this machine has set, reading it never panics.
        let _ = Config::from_env();
    }
}
