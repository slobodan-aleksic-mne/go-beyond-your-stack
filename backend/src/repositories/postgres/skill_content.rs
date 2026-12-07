//! `PgSkillContentRepository`: the AI's step notes in `skill_contents`.

use async_trait::async_trait;
use sqlx::PgPool;
use sqlx::types::Json;

use crate::domain::skill_content::AiNotes;
use crate::ports::repositories::{ContentKey, RepoError, SkillContentRepository};

/// The notes cache in Postgres.
#[derive(Debug, Clone)]
pub struct PgSkillContentRepository {
    pool: PgPool,
}

impl PgSkillContentRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SkillContentRepository for PgSkillContentRepository {
    async fn get(&self, key: &ContentKey) -> Result<Option<AiNotes>, RepoError> {
        let row: Option<(Json<serde_json::Value>,)> = sqlx::query_as(
            "SELECT content FROM skill_contents
             WHERE skill_id = $1 AND target_level = $2 AND home_key = $3 AND source = 'ai'",
        )
        .bind(key.skill.0)
        .bind(i16::from(key.target))
        .bind(&key.home)
        .fetch_optional(&self.pool)
        .await?;
        row.map(|(Json(value),)| {
            serde_json::from_value(value).map_err(|e| RepoError::Corrupt(e.to_string()))
        })
        .transpose()
    }

    async fn put(&self, key: &ContentKey, notes: &AiNotes) -> Result<(), RepoError> {
        sqlx::query(
            "INSERT INTO skill_contents (skill_id, target_level, home_key, source, content)
             VALUES ($1, $2, $3, 'ai', $4)
             ON CONFLICT (skill_id, target_level, home_key) DO UPDATE SET content = EXCLUDED.content",
        )
        .bind(key.skill.0)
        .bind(i16::from(key.target))
        .bind(&key.home)
        .bind(Json(notes))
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
    use crate::domain::skill_content::LessonSection;

    /// A stored skill and its cache key.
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
            home: "Python".into(),
        }
    }

    #[sqlx::test]
    async fn a_newer_note_replaces_the_stored_one(pool: PgPool) {
        let (repo, key) = (
            PgSkillContentRepository::new(pool.clone()),
            key(&pool).await,
        );
        assert_eq!(repo.get(&key).await.unwrap(), None);
        let notes = |t: &str| AiNotes {
            transfer: t.into(),
            lesson: vec![LessonSection {
                title: "A".into(),
                text: "a".into(),
            }],
        };
        repo.put(&key, &notes("first")).await.unwrap();
        repo.put(&key, &notes("second")).await.unwrap();
        assert_eq!(
            repo.get(&key).await.unwrap(),
            Some(notes("second")),
            "a newer write replaces"
        );
    }

    #[sqlx::test]
    async fn stored_notes_of_another_shape_are_corrupt(pool: PgPool) {
        let key = key(&pool).await;
        sqlx::query(
            "INSERT INTO skill_contents (skill_id, target_level, home_key, source, content)
             VALUES ($1, 3, 'Python', 'ai', '[1]')",
        )
        .bind(key.skill.0)
        .execute(&pool)
        .await
        .unwrap();
        let error = PgSkillContentRepository::new(pool)
            .get(&key)
            .await
            .unwrap_err();
        assert!(matches!(error, RepoError::Corrupt(_)), "{error}");
    }
}
