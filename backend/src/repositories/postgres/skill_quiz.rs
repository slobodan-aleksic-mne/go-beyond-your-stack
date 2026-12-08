//! `PgSkillQuizRepository`: the AI's level quizzes in `skill_quizzes`.

use async_trait::async_trait;
use sqlx::PgPool;
use sqlx::types::Json;
use uuid::Uuid;

use crate::domain::skill_quiz::AiQuiz;
use crate::domain::{SkillId, SkillQuizId};
use crate::ports::repositories::{ContentKey, RepoError, SkillQuizRepository, StoredQuiz};

/// Quizzes in Postgres.
#[derive(Debug, Clone)]
pub struct PgSkillQuizRepository {
    pool: PgPool,
}

impl PgSkillQuizRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// A `skill_quizzes` row.
struct QuizRow {
    id: Uuid,
    skill_id: Uuid,
    questions: serde_json::Value,
}

/// A stored row; questions of another shape are corrupt data.
fn stored(row: QuizRow) -> Result<StoredQuiz, RepoError> {
    let quiz: AiQuiz =
        serde_json::from_value(row.questions).map_err(|e| RepoError::Corrupt(e.to_string()))?;
    // Checked again, so a hand-edited row can never reach the scoring.
    let quiz = quiz
        .checked()
        .ok_or(RepoError::Corrupt("quiz breaks the rules".into()))?;
    Ok(StoredQuiz {
        id: SkillQuizId(row.id),
        skill: SkillId(row.skill_id),
        quiz,
    })
}

#[async_trait]
impl SkillQuizRepository for PgSkillQuizRepository {
    async fn get(&self, key: &ContentKey) -> Result<Option<StoredQuiz>, RepoError> {
        let row = sqlx::query_as!(
            QuizRow,
            "SELECT id, skill_id, questions FROM skill_quizzes
             WHERE skill_id = $1 AND target_level = $2 AND home_key = $3",
            key.skill.0,
            i16::from(key.target),
            &key.home
        )
        .fetch_optional(&self.pool)
        .await?;
        row.map(stored).transpose()
    }

    async fn by_id(&self, id: SkillQuizId) -> Result<Option<StoredQuiz>, RepoError> {
        let row = sqlx::query_as!(
            QuizRow,
            "SELECT id, skill_id, questions FROM skill_quizzes WHERE id = $1",
            id.0
        )
        .fetch_optional(&self.pool)
        .await?;
        row.map(stored).transpose()
    }

    async fn put(&self, key: &ContentKey, quiz: &AiQuiz) -> Result<StoredQuiz, RepoError> {
        sqlx::query!(
            "INSERT INTO skill_quizzes (id, skill_id, target_level, home_key, questions)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (skill_id, target_level, home_key) DO NOTHING",
            SkillQuizId::new().0,
            key.skill.0,
            i16::from(key.target),
            &key.home,
            Json(quiz) as _
        )
        .execute(&self.pool)
        .await?;
        self.get(key).await?.ok_or(RepoError::NotFound("quiz"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::skill_quiz::tests::quiz;

    /// A stored skill and its key.
    async fn key(pool: &PgPool) -> ContentKey {
        let skill = SkillId(Uuid::now_v7());
        sqlx::query("INSERT INTO skills (id, name, source) VALUES ($1, 'Ecto', 'stack')")
            .bind(skill.0)
            .execute(pool)
            .await
            .unwrap();
        ContentKey {
            skill,
            target: 3,
            home: String::new(),
        }
    }

    #[sqlx::test]
    async fn the_first_quiz_stays_and_is_found_by_id(pool: PgPool) {
        let (repo, key) = (PgSkillQuizRepository::new(pool.clone()), key(&pool).await);
        assert_eq!(repo.get(&key).await.unwrap(), None);
        let first = repo.put(&key, &quiz()).await.unwrap();
        let mut other = quiz();
        other.questions[0].question = "Another?".into();
        assert_eq!(
            repo.put(&key, &other).await.unwrap(),
            first,
            "the first write wins"
        );
        assert_eq!(repo.by_id(first.id).await.unwrap(), Some(first));
        assert_eq!(repo.by_id(SkillQuizId::new()).await.unwrap(), None);
    }

    #[sqlx::test]
    async fn stored_questions_of_another_shape_are_corrupt(pool: PgPool) {
        let key = key(&pool).await;
        sqlx::query(
            "INSERT INTO skill_quizzes (id, skill_id, target_level, home_key, questions)
             VALUES ($1, $2, 3, '', '[1]')",
        )
        .bind(Uuid::now_v7())
        .bind(key.skill.0)
        .execute(&pool)
        .await
        .unwrap();
        let error = PgSkillQuizRepository::new(pool)
            .get(&key)
            .await
            .unwrap_err();
        assert!(matches!(error, RepoError::Corrupt(_)), "{error}");
    }
}
