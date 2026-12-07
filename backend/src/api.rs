//! HTTP adapter: routes, handlers and DTOs per entity, plus the shared extractors, paging
//! and hardening every route uses.

pub mod extract;
pub mod hardening;
pub mod paging;

pub use hardening::harden;
