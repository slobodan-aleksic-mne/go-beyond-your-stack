//! `PgUserProjectRepository`: `user_projects` and `user_project_skills`.

use std::collections::HashMap;

use async_trait::async_trait;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::user_skill::merge;
use super::{begin_write, span, year_column};
use crate::domain::{
    SkillId, SkillMerge, UserId, UserProject, UserProjectId, UserRoleId, UserSkillInput,
};
use crate::ports::{RepoError, UserProjectRepository};

/// Projects in Postgres.
#[derive(Debug, Clone)]
pub struct PgUserProjectRepository {
    pool: PgPool,
}

impl PgUserProjectRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Writes the project and sets its links to exactly its skills: a new one when `create`, else
/// only over the user's own stored row. `false` when nothing was written (no such project).
pub(super) async fn upsert(
    tx: &mut Transaction<'static, Postgres>,
    user: UserId,
    project: &UserProject,
    create: bool,
) -> Result<bool, RepoError> {
    let saved = sqlx::query!(
        "INSERT INTO user_projects (id, user_id, user_role_id, name, summary, start_year, end_year)
         SELECT $1, $2, $3, $4, $5, $6, $7
         WHERE $8 OR EXISTS (SELECT 1 FROM user_projects WHERE id = $1 AND user_id = $2)
         ON CONFLICT (id) DO UPDATE SET user_role_id = EXCLUDED.user_role_id,
             name = EXCLUDED.name, summary = EXCLUDED.summary,
             start_year = EXCLUDED.start_year, end_year = EXCLUDED.end_year
         WHERE user_projects.user_id = EXCLUDED.user_id",
        project.id.0,
        user.0,
        project.role.map(|role| role.0),
        &project.name,
        &project.summary,
        year_column(project.span.start),
        project.span.end.map(year_column),
        create
    )
    .execute(&mut **tx)
    .await?;
    // A row that was not written (no such project of this user) keeps its links untouched.
    let written = saved.rows_affected() > 0;
    if written {
        let skills: Vec<Uuid> = project.skills.iter().map(|s| s.0).collect();
        sqlx::query!(
            "DELETE FROM user_project_skills WHERE user_project_id = $1",
            project.id.0
        )
        .execute(&mut **tx)
        .await?;
        sqlx::query!(
            "INSERT INTO user_project_skills (user_project_id, skill_id) SELECT $1, UNNEST($2::uuid[])",
            project.id.0,
            &skills
        )
        .execute(&mut **tx)
        .await?;
    }
    Ok(written)
}

#[async_trait]
impl UserProjectRepository for PgUserProjectRepository {
    async fn list(&self, user: UserId) -> Result<Vec<UserProject>, RepoError> {
        let rows = sqlx::query!(
            "SELECT id, user_role_id, name, summary, start_year, end_year
             FROM user_projects WHERE user_id = $1 ORDER BY id",
            user.0
        )
        .fetch_all(&self.pool)
        .await?;
        let links = sqlx::query!(
            "SELECT ps.user_project_id, ps.skill_id FROM user_project_skills ps
             JOIN user_projects p ON p.id = ps.user_project_id WHERE p.user_id = $1",
            user.0
        )
        .fetch_all(&self.pool)
        .await?;
        let mut skills: HashMap<Uuid, Vec<SkillId>> = HashMap::new();
        for link in links {
            (skills.entry(link.user_project_id).or_default()).push(SkillId(link.skill_id));
        }
        rows.into_iter()
            .map(|row| {
                let start = (row.start_year)
                    .ok_or_else(|| RepoError::Corrupt(format!("project {} has no year", row.id)))?;
                Ok(UserProject {
                    id: UserProjectId(row.id),
                    role: row.user_role_id.map(UserRoleId),
                    name: row.name,
                    summary: row.summary,
                    span: span(start, row.end_year)?,
                    skills: skills.remove(&row.id).unwrap_or_default(),
                })
            })
            .collect()
    }

    async fn save(
        &self,
        user: UserId,
        project: &UserProject,
        profile: &[UserSkillInput],
        is_new: bool,
    ) -> Result<SkillMerge, RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        if !upsert(&mut tx, user, project, is_new).await? {
            return Err(RepoError::NotFound("project"));
        }
        let merged = merge(&mut tx, user, profile).await?;
        tx.commit().await?;
        Ok(merged)
    }

    async fn delete(&self, user: UserId, project: UserProjectId) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        sqlx::query!(
            "DELETE FROM user_projects WHERE id = $1 AND user_id = $2",
            project.0,
            user.0
        )
        .execute(&mut *tx)
        .await?;
        Ok(tx.commit().await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::postgres::testing::journey;

    #[sqlx::test]
    async fn a_project_without_a_year_is_corrupt_data(pool: PgPool) {
        let (user, _, _) = journey(&pool).await;
        let projects = PgUserProjectRepository::new(pool.clone());
        let insert =
            "INSERT INTO user_projects (id, user_id, name, start_year) VALUES ($1, $2, 'Shop', $3)";
        let add = async |year: Option<i16>| {
            let query = sqlx::query(insert).bind(Uuid::now_v7()).bind(user.0);
            query.bind(year).execute(&pool).await.unwrap();
        };
        add(Some(2021)).await;
        let listed = projects.list(user).await.unwrap();
        assert!(
            listed
                .iter()
                .any(|p| p.name == "Shop" && p.span.start == 2021)
        );
        add(None).await;
        let broken = projects.list(user).await;
        assert!(matches!(broken, Err(RepoError::Corrupt(_))));
    }
}
