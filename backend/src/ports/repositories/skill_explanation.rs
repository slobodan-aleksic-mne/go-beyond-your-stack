//! The AI's answers to the "explain more" actions, cached once per step and kind
//! (`skill_explanations`).

use async_trait::async_trait;

use crate::domain::skill_content::ExplainKind;
use crate::domain::skill_explanation::AiAnswer;
use crate::ports::RepoError;
use crate::ports::repositories::ContentKey;

/// Reads and writes the cached answers.
#[async_trait]
pub trait SkillExplanationRepository: Send + Sync + std::fmt::Debug {
    /// The answer to `kind` for `key`, if it was written before.
    async fn get(&self, key: &ContentKey, kind: ExplainKind)
    -> Result<Option<AiAnswer>, RepoError>;

    /// Keeps `answer`, replacing any row there (two valid answers are equally good, and a
    /// corrupt row must not make every later ask call the model again).
    async fn put(
        &self,
        key: &ContentKey,
        kind: ExplainKind,
        answer: &AiAnswer,
    ) -> Result<(), RepoError>;
}
