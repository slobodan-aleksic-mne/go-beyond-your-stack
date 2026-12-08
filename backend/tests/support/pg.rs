//! The app on Postgres, and a pool that never connects for the in-memory app.

use std::sync::Arc;

use axum::Router;
use backend::app;
use backend::ports::LlmClient;
use backend::state::{AppState, Repositories};
use sqlx::PgPool;

use super::browser::in_browsers;
use super::{FixedClock, catalog, config, fake_llm, static_dir};

/// A pool that never connects: the in-memory app has no store for the journey tables, whose
/// routes are tested through `pg_app`.
pub fn lazy_pool() -> PgPool {
    PgPool::connect_lazy("postgres://unused@localhost:1/none").unwrap()
}

/// The whole app on Postgres with the fake model: `pool` is migrated and seeded first.
pub async fn pg_app(pool: &PgPool) -> Router {
    pg_app_with(pool, fake_llm()).await
}

/// The whole app on Postgres with `llm`: `pool` is migrated and seeded first.
pub async fn pg_app_with(pool: &PgPool, llm: Arc<dyn LlmClient>) -> Router {
    app_on(pg_repositories(pool, llm).await)
}

/// The Postgres adapters with `llm`, for a test to swap one: `pool` is migrated and seeded.
pub async fn pg_repositories(pool: &PgPool, llm: Arc<dyn LlmClient>) -> Repositories {
    backend::repositories::postgres::migrate(pool)
        .await
        .unwrap();
    let seed = concat!(env!("CARGO_MANIFEST_DIR"), "/seed");
    backend::repositories::seed::run(pool, seed.as_ref())
        .await
        .unwrap();
    Repositories::postgres(pool, Arc::new(FixedClock), catalog(), llm)
}

/// The whole app on `repositories`.
pub fn app_on(repositories: Repositories) -> Router {
    app_with(repositories, &[])
}

/// The whole app on `repositories`, configured from `vars`.
pub fn app_with(repositories: Repositories, vars: &[(&str, &str)]) -> Router {
    in_browsers(app(
        AppState::with(&config(vars), repositories),
        &static_dir(),
        None,
    ))
}
