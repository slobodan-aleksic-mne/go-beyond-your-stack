//! Backend for "Go Beyond Your Stack": hexagonal layers as modules (AGENTS.md,
//! backend/CLAUDE.md). `tests/architecture.rs` keeps the dependencies pointing inward.

pub mod api;
pub mod clock;
pub mod config;
pub mod domain;
pub mod error;
pub mod llm;
pub mod ports;
pub mod repositories;
pub mod services;
pub mod state;
pub mod telemetry;
pub mod views;

use std::{future::Future, path::Path, sync::Arc};

use axum::{
    Router,
    http::{HeaderValue, header},
    routing::any,
};
use sqlx::PgPool;
use tower_http::{
    services::{ServeDir, ServeFile},
    set_header::SetResponseHeaderLayer,
    trace::TraceLayer,
};

use crate::config::Config;
use crate::error::ApiError;
use crate::ports::RepoError;
use crate::state::AppState;

/// Why the server could not start or stopped with an error.
#[derive(Debug, thiserror::Error)]
pub enum StartError {
    /// The database could not be reached, migrated or seeded.
    #[error("database: {0}")]
    Database(#[from] RepoError),
    /// The port could not be bound, or serving failed.
    #[error("server: {0}")]
    Io(#[from] std::io::Error),
}

/// API answers depend on who is signed in, so nothing between here and the browser keeps them.
fn private() -> SetResponseHeaderLayer<HeaderValue> {
    let value = HeaderValue::from_static("no-store");
    SetResponseHeaderLayer::overriding(header::CACHE_CONTROL, value)
}

/// The whole app: the API under `/api`, the built React client for every other path (unknown
/// paths get `index.html`, so client-side routes load), all of it hardened.
pub fn app(state: AppState, static_dir: &Path, cors_origin: Option<HeaderValue>) -> Router {
    // `fallback`, not `not_found_service`: a client route like /profile is a page (200), not a 404.
    let spa = ServeDir::new(static_dir).fallback(ServeFile::new(static_dir.join("index.html")));
    let not_found = || async { ApiError::route_not_found() };
    let router = Router::new()
        .nest("/api", api::routes::router().layer(private()))
        // `nest` does not match the bare prefix with a trailing slash; it is still an API path.
        .route("/api/", any(not_found))
        .fallback_service(spa)
        .layer(TraceLayer::new_for_http())
        .with_state(state);
    api::harden(router, cors_origin)
}

/// Connects to the configured database, then [`serve`]s until `shutdown` completes.
pub async fn run(
    config: Config,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> Result<(), StartError> {
    serve(
        &repositories::postgres::connect(config.database_url.expose()).await?,
        &config,
        shutdown,
    )
    .await
}

/// Migrates and seeds `pool`, binds the configured port, then serves until `shutdown`
/// completes; open requests finish first.
pub async fn serve(
    pool: &PgPool,
    config: &Config,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> Result<(), StartError> {
    repositories::postgres::migrate(pool).await?;
    repositories::seed::run(pool, &config.seed_dir).await?;
    let catalog = Arc::new(repositories::seed::catalog(&config.seed_dir)?);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", config.port)).await?;
    let app = app(
        AppState::build(config, pool, catalog),
        &config.static_dir,
        config.cors_origin.clone(),
    );
    tracing::info!(address = %listener.local_addr()?, provider = ?config.llm.provider, "listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown)
        .await?;
    Ok(())
}

/// Completes on Ctrl-C or SIGTERM (what `docker compose stop` sends), so open requests finish
/// before the process exits. The handlers are installed when this is called, not when the
/// future is first polled, so a signal sent right after "listening" is never missed.
pub fn shutdown_signal() -> impl Future<Output = ()> + Send + 'static {
    use tokio::signal::unix::{SignalKind, signal};
    // If SIGTERM cannot be watched, its branch yields `None` and is disabled; Ctrl-C still works.
    let mut terminate = signal(SignalKind::terminate()).ok();
    async move {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {},
            Some(()) = async { terminate.as_mut()?.recv().await } => {},
        }
        tracing::info!("shutting down");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(port: u16) -> Config {
        let seed = concat!(env!("CARGO_MANIFEST_DIR"), "/seed");
        let vars = [
            ("DATABASE_URL", "postgres://nobody@127.0.0.1:1/none"),
            ("SEED_DIR", seed),
        ];
        let port = port.to_string();
        Config::from_lookup(&|name| match name {
            "PORT" => Some(port.clone()),
            _ => vars
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| (*value).to_owned()),
        })
        .unwrap()
    }

    #[sqlx::test(migrations = false)]
    async fn serves_until_shutdown_after_migrating_and_seeding(pool: PgPool) {
        serve(&pool, &config(0), std::future::ready(()))
            .await
            .unwrap();
        let skills: i64 = sqlx::query_scalar("SELECT count(*) FROM skills WHERE source = 'graph'")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(skills, 100);
    }

    #[sqlx::test]
    async fn a_taken_port_is_an_io_error(pool: PgPool) {
        let taken = std::net::TcpListener::bind("0.0.0.0:0").unwrap();
        let port = taken.local_addr().unwrap().port();
        let error = serve(&pool, &config(port), std::future::ready(()))
            .await
            .unwrap_err();
        assert!(matches!(error, StartError::Io(_)), "{error}");
    }

    #[sqlx::test(migrations = false)]
    async fn runs_on_the_configured_database(pool: PgPool) {
        // The test database sqlx created, reached through the same URL with its own name.
        let url = test_database_url(&pool);
        let mut config = config(0);
        config.database_url = config::Secret::new(url);
        run(config, std::future::ready(())).await.unwrap();
        let titles: i64 = sqlx::query_scalar("SELECT count(*) FROM job_titles")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(titles, 21);
    }

    #[tokio::test]
    async fn an_unreachable_database_stops_the_start() {
        let error = run(config(0), std::future::ready(())).await.unwrap_err();
        assert!(error.to_string().starts_with("database: "));
    }

    /// `DATABASE_URL` pointed at the test database sqlx created for `pool` (query kept).
    fn test_database_url(pool: &PgPool) -> String {
        let base = std::env::var("DATABASE_URL").unwrap();
        let (prefix, rest) = base.rsplit_once('/').unwrap();
        let query = &rest[rest.find('?').unwrap_or(rest.len())..];
        let name = pool.connect_options().get_database().unwrap().to_owned();
        format!("{prefix}/{name}{query}")
    }
}
