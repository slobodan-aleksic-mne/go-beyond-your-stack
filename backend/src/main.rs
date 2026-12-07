//! Server entry point: logs, configuration, then `backend::run` until a shutdown signal.

use std::process::ExitCode;

use backend::{config::Config, run, shutdown_signal, telemetry};

/// Starts the server; exits with a failure code (and a logged reason) if it cannot start or
/// stops with an error.
#[tokio::main]
async fn main() -> ExitCode {
    telemetry::init();
    let result = match Config::from_env() {
        Ok(config) => run(config, shutdown_signal())
            .await
            .map_err(|error| error.to_string()),
        Err(error) => Err(error.to_string()),
    };
    if let Err(error) = &result {
        tracing::error!(%error, "stopped");
    }
    if result.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
