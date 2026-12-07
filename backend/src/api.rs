//! HTTP adapter: routes, handlers and DTOs per entity, plus the shared extractors, paging
//! and hardening every route uses.

pub mod dto;
pub mod extract;
pub mod handlers;
pub mod hardening;
pub mod paging;
pub mod routes;
#[cfg(test)]
pub(crate) mod testing;

pub use hardening::harden;
