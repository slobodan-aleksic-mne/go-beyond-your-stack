//! `seed/project_keywords.json` resolved against the graph.

use serde::Deserialize;

use super::{CatalogError, unknown};
use crate::domain::graph::SkillGraph;
use crate::domain::project_skill::ProjectKeyword;

/// `project_keywords.json` (its `about` text is ignored).
#[derive(Debug, Clone, Deserialize)]
pub struct KeywordFile {
    /// The words per skill, most important skill first.
    pub keywords: Vec<KeywordRow>,
}

/// The words that point at a skill.
#[derive(Debug, Clone, Deserialize)]
pub struct KeywordRow {
    /// The skill's name.
    pub skill: String,
    /// Why a project with these words needs it.
    pub reason: String,
    /// The words, lowercase.
    pub words: Vec<String>,
}

/// The file's rows with their skills; a skill the graph lacks is an error.
pub(super) fn keywords(
    graph: &SkillGraph,
    file: KeywordFile,
) -> Result<Vec<ProjectKeyword>, CatalogError> {
    let keyword = |row: KeywordRow| {
        let node = graph.named(&row.skill).ok_or_else(|| unknown(&row.skill))?;
        Ok(ProjectKeyword {
            skill_id: node.id,
            reason: row.reason,
            words: row.words,
        })
    };
    file.keywords.into_iter().map(keyword).collect()
}
