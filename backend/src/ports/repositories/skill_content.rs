//! The AI's step notes, cached once per skill, target level and home language
//! (`skill_contents`). Templates are never stored: they are built from the plan on each read.

use async_trait::async_trait;

use crate::domain::SkillId;
use crate::domain::skill_content::AiNotes;
use crate::ports::RepoError;

/// What a cached AI answer is written for.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ContentKey {
    /// The step's skill.
    pub skill: SkillId,
    /// The step's target level.
    pub target: u8,
    /// The home stack the notes bridge from ("Python / Django"); empty when the user has none.
    pub home: String,
}

/// Reads and writes the cached notes.
#[async_trait]
pub trait SkillContentRepository: Send + Sync + std::fmt::Debug {
    /// The AI's notes for `key`, if they were written before.
    async fn get(&self, key: &ContentKey) -> Result<Option<AiNotes>, RepoError>;

    /// Keeps `notes` for `key`, replacing any row there (two valid notes are equally good, and
    /// a corrupt row must not make every later view call the model again).
    async fn put(&self, key: &ContentKey, notes: &AiNotes) -> Result<(), RepoError>;
}
