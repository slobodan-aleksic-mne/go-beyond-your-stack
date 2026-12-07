//! Typed configuration from the environment. Fails fast with a clear message.

use std::{env, fmt, path::PathBuf};

use axum::http::HeaderValue;

mod llm;

pub use llm::{LlmConfig, LlmProvider};

/// A value that must never reach a log: `Debug` prints `***`. Read it with [`Secret::expose`].
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// Wraps a secret value.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// The value, for the one place that sends it (the database driver, the LLM client).
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Everything the server reads from its environment at startup.
pub struct Config {
    /// Postgres connection string (`DATABASE_URL`, required).
    pub database_url: Secret,
    /// Port to listen on (`PORT`, default 8080).
    pub port: u16,
    /// The built React client (`STATIC_DIR`).
    pub static_dir: PathBuf,
    /// The seed files (`SEED_DIR`).
    pub seed_dir: PathBuf,
    /// The LLM client's settings.
    pub llm: LlmConfig,
    /// Only the Vite dev origin, and only when set (`CORS_ORIGIN`).
    pub cors_origin: Option<HeaderValue>,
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

/// A browser origin (`http://localhost:5173`): a scheme, a host, nothing after it.
fn origin(value: &str) -> Result<HeaderValue, ConfigError> {
    let invalid = |reason: &str| ConfigError::Invalid {
        name: "CORS_ORIGIN",
        reason: reason.into(),
    };
    let rest = value
        .strip_prefix("http://")
        .or_else(|| value.strip_prefix("https://"));
    match rest {
        Some(host) if !host.is_empty() && !host.contains('/') => {
            HeaderValue::from_str(value).map_err(|_| invalid("not a valid header value"))
        }
        _ => Err(invalid(
            "use scheme://host[:port], e.g. http://localhost:5173",
        )),
    }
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
            database_url: Secret::new(required(get, "DATABASE_URL")?),
            port,
            static_dir: path("STATIC_DIR", "../frontend/dist").into(),
            seed_dir: path("SEED_DIR", "seed").into(),
            llm: LlmConfig::from_lookup(get)?,
            cors_origin: optional(get, "CORS_ORIGIN")
                .as_deref()
                .map(origin)
                .transpose()?,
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
        assert_eq!(
            config.cors_origin,
            Some(HeaderValue::from_static("http://localhost:5173"))
        );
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
        assert_eq!(failing.llm.api_key.expose(), "");
    }

    #[test]
    fn a_bad_cors_origin_stops_the_start() {
        for bad in [
            "localhost:5173",
            "http://",
            "http://host/path",
            "http://a\u{7f}b",
        ] {
            let error = config(&[DB, ("CORS_ORIGIN", bad)]).unwrap_err();
            assert!(error.to_string().contains("CORS_ORIGIN"), "{bad}");
        }
        assert!(config(&[DB, ("CORS_ORIGIN", "https://app.example")]).is_ok());
    }

    #[test]
    fn secrets_never_print() {
        let config = config(&[
            ("DATABASE_URL", "postgres://app:hunter2@db/app"),
            ("LLM_API_KEY", "sk-1"),
        ])
        .unwrap();
        let printed = format!("{config:?}");
        assert!(!printed.contains("hunter2") && !printed.contains("sk-1"));
        assert_eq!(
            config.database_url.expose(),
            "postgres://app:hunter2@db/app"
        );
    }

    #[test]
    fn the_process_environment_is_read() {
        // Whatever this machine has set, reading it never panics.
        let _ = Config::from_env();
    }
}
