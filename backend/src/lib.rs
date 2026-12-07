//! Backend for "Go Beyond Your Stack": hexagonal layers as modules (AGENTS.md,
//! backend/CLAUDE.md). `tests/architecture.rs` keeps the dependencies pointing inward.

pub mod api;
pub mod config;
pub mod domain;
pub mod error;
pub mod ports;
pub mod repositories;
pub mod services;
pub mod state;
pub mod telemetry;

use std::{future::Future, path::Path};

use axum::{Router, routing::any};
use sqlx::PgPool;
use tower_http::{
    services::{ServeDir, ServeFile},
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

/// The whole app: the API under `/api`, the built React client for every other path (unknown
/// paths get `index.html`, so client-side routes load), all of it hardened.
pub fn app(state: AppState, static_dir: &Path, cors_origin: Option<&str>) -> Router {
    // `fallback`, not `not_found_service`: a client route like /profile is a page (200), not a 404.
    let spa = ServeDir::new(static_dir).fallback(ServeFile::new(static_dir.join("index.html")));
    let not_found = || async { ApiError::route_not_found() };
    let router = Router::new()
        .nest("/api", api::routes::router())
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
        &repositories::postgres::connect(&config.database_url).await?,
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
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", config.port)).await?;
    tracing::info!(address = %listener.local_addr()?, provider = ?config.llm.provider, "listening");
    let app = app(
        AppState::build(config),
        &config.static_dir,
        config.cors_origin.as_deref(),
    );
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown)
        .await?;
    Ok(())
}

/// Completes on Ctrl-C or SIGTERM (what `docker compose stop` sends), so open requests finish
/// before the process exits.
pub async fn shutdown_signal() {
    use tokio::signal::unix::{SignalKind, signal};
    // If SIGTERM cannot be watched, its branch yields `None` and is disabled; Ctrl-C still works.
    let mut terminate = signal(SignalKind::terminate()).ok();
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {},
        Some(()) = async { terminate.as_mut()?.recv().await } => {},
    }
    tracing::info!("shutting down");
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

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
        let skills: i64 = sqlx::query_scalar("SELECT count(*) FROM skills")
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
        let base = std::env::var("DATABASE_URL").unwrap();
        let name = pool.connect_options().get_database().unwrap().to_owned();
        let url = format!("{}/{name}", base.rsplit_once('/').unwrap().0);
        let mut config = config(0);
        config.database_url = url;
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

    #[tokio::test]
    async fn sigterm_and_ctrl_c_both_shut_down() {
        for signal in ["-TERM", "-INT"] {
            let waiting = tokio::spawn(shutdown_signal());
            tokio::time::sleep(Duration::from_millis(100)).await;
            let pid = std::process::id().to_string();
            std::process::Command::new("kill")
                .args([signal, &pid])
                .status()
                .unwrap();
            tokio::time::timeout(Duration::from_secs(5), waiting)
                .await
                .unwrap()
                .unwrap();
        }
    }
}
