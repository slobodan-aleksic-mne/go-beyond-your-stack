//! `PgSkillRepository`: `skills` and `skill_relations`.

use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::graph::GraphNode;
use crate::domain::{SkillId, SkillKind, SkillSource, UserId};
use crate::ports::{RepoError, SkillRepository};

/// Skills in Postgres.
#[derive(Debug, Clone)]
pub struct PgSkillRepository {
    pool: PgPool,
}

impl PgSkillRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// The stored `kind` text as a [`SkillKind`]; unknown text is corrupt data.
fn kind_of(text: &str) -> Result<SkillKind, RepoError> {
    text.parse()
        .map_err(|e: crate::domain::skill::UnknownSkillKind| RepoError::Corrupt(e.to_string()))
}

#[async_trait]
impl SkillRepository for PgSkillRepository {
    async fn existing(&self, ids: &[SkillId]) -> Result<Vec<SkillId>, RepoError> {
        let ids: Vec<Uuid> = ids.iter().map(|id| id.0).collect();
        let found: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM skills WHERE id = ANY($1)")
            .bind(&ids)
            .fetch_all(&self.pool)
            .await?;
        Ok(found.into_iter().map(SkillId).collect())
    }

    async fn graph(&self) -> Result<Vec<GraphNode>, RepoError> {
        type Row = (Uuid, String, String, Option<Uuid>, String, Option<String>);
        let rows: Vec<Row> =
            sqlx::query_as("SELECT id, name, kind, parent_id, source, category FROM skills")
                .fetch_all(&self.pool)
                .await?;
        rows.into_iter()
            .map(|(id, name, kind, parent, source, category)| {
                Ok(GraphNode {
                    id: SkillId(id),
                    name,
                    kind: kind_of(&kind)?,
                    parent: parent.map(SkillId),
                    source: SkillSource::parse(&source, category.as_deref())
                        .map_err(|e| RepoError::Corrupt(e.to_string()))?,
                })
            })
            .collect()
    }

    async fn find_or_create_custom(&self, name: &str, user: UserId) -> Result<SkillId, RepoError> {
        // The unique index on lower(name) makes a second insert a no-op, also under a race.
        sqlx::query(
            "INSERT INTO skills (id, name, source, created_by) VALUES ($1, $2, 'custom', $3)
             ON CONFLICT ((lower(name))) DO NOTHING",
        )
        .bind(SkillId::new_custom().0)
        .bind(name)
        .bind(user.0)
        .execute(&self.pool)
        .await?;
        let id: Uuid = sqlx::query_scalar("SELECT id FROM skills WHERE lower(name) = lower($1)")
            .bind(name)
            .fetch_one(&self.pool)
            .await?;
        Ok(SkillId(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_kinds_parse_or_are_corrupt() {
        assert_eq!(kind_of("platform").unwrap(), SkillKind::Platform);
        assert!(matches!(kind_of("other"), Err(RepoError::Corrupt(_))));
    }

    #[sqlx::test]
    async fn a_plan_skill_without_its_category_is_corrupt(pool: PgPool) {
        sqlx::query("INSERT INTO skills (id, name, source) VALUES ($1, 'Odd', 'plan')")
            .bind(Uuid::now_v7())
            .execute(&pool)
            .await
            .unwrap();
        let error = PgSkillRepository::new(pool).graph().await.unwrap_err();
        assert!(matches!(error, RepoError::Corrupt(_)), "{error}");
    }
}
