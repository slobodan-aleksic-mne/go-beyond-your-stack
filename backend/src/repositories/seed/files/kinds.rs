//! The format of `seed/skill_kinds.json`.

use serde::Deserialize;

use crate::repositories::seed::ordered::Ordered;

/// `skill_kinds.json` (its `about` text is ignored).
#[derive(Deserialize)]
pub(super) struct KindsFile {
    /// Each home stack row and its graph language (`None`: not in the graph).
    pub languages: Ordered<Option<String>>,
    /// Skills whose children need them first.
    pub platforms: Vec<String>,
    /// Skills that only name a category.
    pub groups: Vec<String>,
    /// Skills never suggested.
    pub minor: Vec<String>,
    /// Links `skills.json` has the wrong way round.
    pub reversed: Vec<Reversed>,
}

/// One link `skills.json` has the wrong way round.
#[derive(Deserialize)]
pub(super) struct Reversed {
    /// The real child, stored as the parent.
    pub parent: String,
    /// The real parent, stored as the child.
    pub child: String,
}
