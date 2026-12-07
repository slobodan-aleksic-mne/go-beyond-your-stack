//! `PgSkillExplanationRepository`: the AI's "explain more" answers in `skill_explanations`.

use async_trait::async_trait;
use sqlx::PgPool;
use sqlx::types::Json;

use crate::domain::skill_content::ExplainKind;
use crate::domain::skill_explanation::AiAnswer;
use crate::ports::repositories::{ContentKey, RepoError, SkillExplanationRepository};

/// The answers cache in Postgres.
#[derive(Debug, Clone)]
pub struct PgSkillExplanationRepository {
    pool: PgPool,
}

impl PgSkillExplanationRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SkillExplanationRepository for PgSkillExplanationRepository {
    async fn get(
        &self,
        key: &ContentKey,
        kind: ExplainKind,
    ) -> Result<Option<AiAnswer>, RepoError> {
        let row: Option<(Json<serde_json::Value>,)> = sqlx::query_as(
            "SELECT answer FROM skill_explanations
             WHERE skill_id = $1 AND target_level = $2 AND home_key = $3 AND kind = $4",
        )
        .bind(key.skill.0)
        .bind(i16::from(key.target))
        .bind(&key.home)
        .bind(kind.as_str())
        .fetch_optional(&self.pool)
        .await?;
        row.map(|(Json(value),)| {
            serde_json::from_value(value).map_err(|e| RepoError::Corrupt(e.to_string()))
        })
        .transpose()
    }

    async fn put(
        &self,
        key: &ContentKey,
        kind: ExplainKind,
        answer: &AiAnswer,
    ) -> Result<(), RepoError> {
        sqlx::query(
            "INSERT INTO skill_explanations (skill_id, target_level, home_key, kind, answer)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (skill_id, target_level, home_key, kind) DO UPDATE SET answer = EXCLUDED.answer",
        )
        .bind(key.skill.0)
        .bind(i16::from(key.target))
        .bind(&key.home)
        .bind(kind.as_str())
        .bind(Json(answer))
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::domain::SkillId;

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
    async fn a_newer_answer_replaces_the_stored_one_per_kind(pool: PgPool) {
        let (repo, key) = (
            PgSkillExplanationRepository::new(pool.clone()),
            key(&pool).await,
        );
        let answer = |t: &str| AiAnswer { text: t.into() };
        assert_eq!(repo.get(&key, ExplainKind::Example).await.unwrap(), None);
        repo.put(&key, ExplainKind::Example, &answer("first"))
            .await
            .unwrap();
        repo.put(&key, ExplainKind::Example, &answer("second"))
            .await
            .unwrap();
        let got = repo.get(&key, ExplainKind::Example).await.unwrap();
        assert_eq!(got, Some(answer("second")), "a newer write replaces");
        assert_eq!(repo.get(&key, ExplainKind::Mistakes).await.unwrap(), None);
    }

    #[sqlx::test]
    async fn stored_answers_of_another_shape_are_corrupt(pool: PgPool) {
        let key = key(&pool).await;
        sqlx::query(
            "INSERT INTO skill_explanations (skill_id, target_level, home_key, kind, answer)
             VALUES ($1, 3, '', 'home', '[1]')",
        )
        .bind(key.skill.0)
        .execute(&pool)
        .await
        .unwrap();
        let repo = PgSkillExplanationRepository::new(pool);
        let error = repo.get(&key, ExplainKind::Home).await.unwrap_err();
        assert!(matches!(error, RepoError::Corrupt(_)), "{error}");
    }
}
