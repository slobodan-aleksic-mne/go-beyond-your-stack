//! Idempotent seeding of the reference data from `seed/`: graph skills and their relations,
//! the home stack tiers and distances, and the job titles. Custom skills are never touched.

mod catalog;
mod files;
mod ordered;
mod stacks;
mod upsert;

pub use catalog::catalog;
pub use upsert::{SeedReport, run};
