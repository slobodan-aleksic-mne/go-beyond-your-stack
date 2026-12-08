//! Shared test setup: configuration, app state on in-memory or Postgres repositories, and
//! calls to the app without a network.

pub mod ana;
pub mod browser;
pub mod http;
pub mod in_memory;
pub mod llm;
pub mod pg;

pub use http::{delete, get, patch, post, put};
// `app_with` serves tests/llm_fallback.rs; the api binary never configures a provider.
#[allow(unused_imports)]
pub use pg::app_with;
pub use pg::{app_on, lazy_pool, pg_app, pg_app_with, pg_repositories};

use std::{
    fs,
    path::PathBuf,
    sync::{Arc, OnceLock},
};

use axum::Router;
use backend::domain::stack_catalog::StackCatalog;
use backend::llm::{FakeProvider, Limits, ResilientLlm};
use backend::ports::Clock;
use backend::ports::LlmClient;
use backend::repositories::postgres::{
    PgSkillContentRepository, PgSkillExplanationRepository, PgSkillQuizRepository,
    PgUserCustomSkillDraftRepository, PgUserGapItemRepository, PgUserPathRepository,
};
use backend::state::{AppState, Repositories};
use backend::{app, config::Config};

use browser::in_browsers;
use in_memory::{
    InMemoryJobTitleRepository, InMemorySessionRepository, InMemorySkillCompletionRepository,
    InMemorySkillRepository, InMemoryUserGoalRepository, InMemoryUserProjectRepository,
    InMemoryUserRepository, InMemoryUserRoleRepository, InMemoryUserSettingRepository,
    InMemoryUserSkillRepository, Store,
};

/// The year every test runs in, so year checks and "now" never drift.
pub const THIS_YEAR: u16 = 2026;

/// A clock stopped in [`THIS_YEAR`].
#[derive(Debug)]
pub struct FixedClock;

impl Clock for FixedClock {
    fn this_year(&self) -> u16 {
        THIS_YEAR
    }

    /// The real date: Postgres stamps plan starts and completions with it.
    fn today(&self) -> chrono::NaiveDate {
        chrono::Utc::now().date_naive()
    }
}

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

/// The stack catalog from the real seed files, read once.
pub fn catalog() -> Arc<StackCatalog> {
    static CATALOG: OnceLock<Arc<StackCatalog>> = OnceLock::new();
    CATALOG
        .get_or_init(|| {
            let seed = concat!(env!("CARGO_MANIFEST_DIR"), "/seed");
            Arc::new(backend::repositories::seed::catalog(seed.as_ref()).unwrap())
        })
        .clone()
}

/// Every service on in-memory repositories over `store`.
pub fn test_state(vars: &[(&str, &str)], store: &Store) -> AppState {
    let repositories = Repositories {
        users: Arc::new(InMemoryUserRepository(store.clone())),
        user_settings: Arc::new(InMemoryUserSettingRepository(store.clone())),
        user_skills: Arc::new(InMemoryUserSkillRepository(store.clone())),
        sessions: Arc::new(InMemorySessionRepository(store.clone())),
        skills: Arc::new(InMemorySkillRepository(store.clone())),
        job_titles: Arc::new(InMemoryJobTitleRepository(store.clone())),
        user_roles: Arc::new(InMemoryUserRoleRepository(store.clone())),
        user_projects: Arc::new(InMemoryUserProjectRepository(store.clone())),
        user_goals: Arc::new(InMemoryUserGoalRepository),
        user_gap_items: Arc::new(PgUserGapItemRepository::new(lazy_pool())),
        user_paths: Arc::new(PgUserPathRepository::new(lazy_pool())),
        skill_completions: Arc::new(InMemorySkillCompletionRepository),
        skill_contents: Arc::new(PgSkillContentRepository::new(lazy_pool())),
        skill_explanations: Arc::new(PgSkillExplanationRepository::new(lazy_pool())),
        skill_quizzes: Arc::new(PgSkillQuizRepository::new(lazy_pool())),
        user_custom_skill_drafts: Arc::new(PgUserCustomSkillDraftRepository::new(lazy_pool())),
        clock: Arc::new(FixedClock),
        catalog: catalog(),
        llm: fake_llm(),
    };
    AppState::with(&config(vars), repositories)
}

/// The fake model inside the real wrapper, as `LLM_PROVIDER=fake` builds it.
pub fn fake_llm() -> Arc<dyn LlmClient> {
    Arc::new(ResilientLlm::new(FakeProvider, Limits::default()))
}

/// The whole app as Docker serves it, on a fresh in-memory store, from the given variables.
pub fn test_app(vars: &[(&str, &str)]) -> Router {
    in_browsers(app(test_state(vars, &Store::seeded()), &static_dir(), None))
}

/// The whole app on in-memory repositories over `store`.
pub fn memory_app(store: &Store) -> Router {
    in_browsers(app(test_state(&[], store), &static_dir(), None))
}
