//! Tracing setup: `RUST_LOG` filters, plain formatted output.

use tracing_subscriber::{EnvFilter, fmt};

/// Installs the global subscriber (`info` unless `RUST_LOG` says otherwise). Only the first
/// call installs one; later calls (tests) keep it.
pub fn init() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = fmt().with_env_filter(filter).with_target(true).try_init();
}

#[cfg(test)]
mod tests {
    #[test]
    fn init_can_run_twice() {
        super::init();
        super::init();
        tracing::info!("telemetry works");
    }
}
