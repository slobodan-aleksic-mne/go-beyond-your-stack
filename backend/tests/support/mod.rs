//! Shared test setup: configuration, app state on in-memory or Postgres repositories, and
//! calls to the app without a network.

pub mod ana;
pub mod http;
pub mod in_memory;

pub use http::{delete, get, patch, post};

use std::{
    fs,
    path::PathBuf,
    sync::{Arc, OnceLock},
};

use axum::Router;
use backend::services::{HealthService, SessionService, UserService, UserSettingService};
use backend::{app, config::Config, state::AppState};
use sqlx::PgPool;

use in_memory::{
    InMemorySessionRepository, InMemorySkillRepository, InMemoryUserRepository,
    InMemoryUserSettingRepository, InMemoryUserSkillRepository, Store,
};

/// A configuration from the given variables plus a dummy database URL.
pub fn config(vars: &[(&str, &str)]) -> Config {
    Config::from_lookup(&|name| match name {
        "DATABASE_URL" => Some("postgres://unused".to_owned()),
        _ => vars
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_owned()),
    })
    .unwrap()
}

/// A built React client (`index.html` and one asset) in cargo's per-target test folder, written
/// once per test run (tests run in parallel and must never read a half-written file).
pub fn static_dir() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("dist");
        fs::create_dir_all(dir.join("assets")).unwrap();
        fs::write(dir.join("index.html"), "<!doctype html><title>app</title>").unwrap();
        fs::write(dir.join("assets/app.js"), "console.log('app')").unwrap();
        dir
    })
    .clone()
}

/// Every service on in-memory repositories over `store`.
pub fn test_state(vars: &[(&str, &str)], store: &Store) -> AppState {
    let config = config(vars);
    let is_ai_configured = config.llm.provider != backend::config::LlmProvider::Failing;
    let user = Arc::new(UserService::new(
        Arc::new(InMemoryUserRepository(store.clone())),
        Arc::new(InMemoryUserSkillRepository(store.clone())),
        Arc::new(InMemorySkillRepository(store.clone())),
    ));
    AppState {
        health: Arc::new(HealthService::new(is_ai_configured)),
        session: Arc::new(SessionService::new(
            Arc::new(InMemorySessionRepository(store.clone())),
            user.clone(),
        )),
        user_setting: Arc::new(UserSettingService::new(Arc::new(
            InMemoryUserSettingRepository(store.clone()),
        ))),
        user,
    }
}

/// The whole app as Docker serves it, on a fresh in-memory store, from the given variables.
pub fn test_app(vars: &[(&str, &str)]) -> Router {
    app(test_state(vars, &Store::seeded()), &static_dir(), None)
}

/// The whole app on in-memory repositories over `store`.
pub fn memory_app(store: &Store) -> Router {
    app(test_state(&[], store), &static_dir(), None)
}

/// The whole app on Postgres: `pool` is migrated and seeded first.
pub async fn pg_app(pool: &PgPool) -> Router {
    backend::repositories::postgres::migrate(pool)
        .await
        .unwrap();
    let seed = concat!(env!("CARGO_MANIFEST_DIR"), "/seed");
    backend::repositories::seed::run(pool, seed.as_ref())
        .await
        .unwrap();
    app(AppState::build(&config(&[]), pool), &static_dir(), None)
}
