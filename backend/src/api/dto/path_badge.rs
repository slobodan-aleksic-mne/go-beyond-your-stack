//! DTOs for `/api/v1/users/{user_id}/paths/{path_id}/badges` (route 49).

use serde::Serialize;
use ts_rs::TS;

use crate::domain::path_badge::Badge;
use crate::services::path_badge::PathBadges;

/// One badge (`Badge` in the client).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PathBadge {
    /// Its id.
    pub id: String,
    /// "Bridge builder".
    pub title: String,
    /// How it is earned.
    pub description: String,
    /// "2/3".
    pub progress: String,
    /// Earned.
    pub earned: bool,
    /// Earned by the last step done.
    pub is_new: bool,
}

impl From<Badge> for PathBadge {
    fn from(b: Badge) -> Self {
        Self {
            id: b.id,
            title: b.title,
            description: b.description,
            progress: b.progress,
            earned: b.earned,
            is_new: b.is_new,
        }
    }
}

/// One path's badges (`PathBadges` in the client).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PathBadgeList {
    /// The goal's title.
    pub title: String,
    /// Badges earned.
    pub earned: u32,
    /// Every badge.
    pub total: u32,
    /// The badges.
    pub items: Vec<PathBadge>,
}

impl PathBadgeList {
    /// The list of `items` under `title`, with its counts.
    #[must_use]
    pub fn of(title: String, items: Vec<Badge>) -> Self {
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        Self {
            title,
            earned: count(items.iter().filter(|b| b.earned).count()),
            total: count(items.len()),
            items: items.into_iter().map(PathBadge::from).collect(),
        }
    }
}

impl From<PathBadges> for PathBadgeList {
    fn from(b: PathBadges) -> Self {
        Self::of(b.title, b.items)
    }
}
