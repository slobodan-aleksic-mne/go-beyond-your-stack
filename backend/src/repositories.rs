//! Adapters for the repository ports. The only layer (with `llm/`) that touches sqlx.

pub mod postgres;
pub mod seed;
