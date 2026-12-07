//! Backend for "Go Beyond Your Stack": hexagonal layers as modules (AGENTS.md,
//! backend/CLAUDE.md). `tests/architecture.rs` keeps the dependencies pointing inward.

pub mod api;
pub mod config;
pub mod domain;
pub mod error;
pub mod ports;
pub mod repositories;
pub mod services;
pub mod telemetry;
