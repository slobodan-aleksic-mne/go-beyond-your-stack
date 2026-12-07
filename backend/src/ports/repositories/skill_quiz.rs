//! The AI's level quizzes, stored once per skill, target level and home stack with their
//! answers (`skill_quizzes`); the API scores attempts from them.

use async_trait::async_trait;

use crate::domain::skill_quiz::AiQuiz;
use crate::domain::{SkillId, SkillQuizId};
use crate::ports::RepoError;
use crate::ports::repositories::ContentKey;

/// A stored quiz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredQuiz {
    /// Its id.
    pub id: SkillQuizId,
    /// The skill it tests.
    pub skill: SkillId,
    /// The questions with their answers.
    pub quiz: AiQuiz,
}

/// Reads and writes quizzes.
#[async_trait]
pub trait SkillQuizRepository: Send + Sync + std::fmt::Debug {
    /// The quiz for `key`, if one was written.
    async fn get(&self, key: &ContentKey) -> Result<Option<StoredQuiz>, RepoError>;

    /// The quiz `id`, if it exists.
    async fn by_id(&self, id: SkillQuizId) -> Result<Option<StoredQuiz>, RepoError>;

    /// Stores `quiz` for `key` and returns the stored one: the first write wins, so two at
    /// once give both callers the same quiz.
    async fn put(&self, key: &ContentKey, quiz: &AiQuiz) -> Result<StoredQuiz, RepoError>;
}
