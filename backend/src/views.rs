//! What the screens show: pure functions that turn the domain's facts into ready views with their
//! texts, labels and layout. The rules are in `domain/`, which never imports this layer (see
//! `tests/architecture.rs`); services call both.

pub mod path_badge;
pub mod path_progress_report;
pub mod skill_tree;
pub mod user_gap_item;
pub mod user_gap_preview;
pub mod user_goal;
pub mod user_goal_preview;
pub mod user_path;
