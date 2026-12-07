//! `PgUserRoleRepository`: `user_roles` and `user_role_skills`; a role's write also saves its
//! projects (through the project repository's upsert) and raises the profile.

use std::collections::HashMap;

use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use super::user_project::upsert;
use super::user_skill::merge;
use super::{begin_write, span, year_column};
use crate::domain::{
    SkillId, SkillMerge, UserId, UserProject, UserProjectId, UserRole, UserRoleId, UserSkillInput,
};
use crate::ports::{RepoError, UserRoleRepository};

/// Roles in Postgres.
#[derive(Debug, Clone)]
pub struct PgUserRoleRepository {
    pool: PgPool,
}

impl PgUserRoleRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// A `user_roles` row.
type RoleRow = (Uuid, String, String, i16, Option<i16>);

#[async_trait]
impl UserRoleRepository for PgUserRoleRepository {
    async fn list(&self, user: UserId) -> Result<Vec<UserRole>, RepoError> {
        let rows: Vec<RoleRow> = sqlx::query_as(
            "SELECT id, title, company, start_year, end_year FROM user_roles
             WHERE user_id = $1 ORDER BY id",
        )
        .bind(user.0)
        .fetch_all(&self.pool)
        .await?;
        let links: Vec<(Uuid, Uuid)> = sqlx::query_as(
            "SELECT rs.user_role_id, rs.skill_id FROM user_role_skills rs
             JOIN user_roles r ON r.id = rs.user_role_id WHERE r.user_id = $1",
        )
        .bind(user.0)
        .fetch_all(&self.pool)
        .await?;
        let mut skills: HashMap<Uuid, Vec<SkillId>> = HashMap::new();
        for (role, skill) in links {
            skills.entry(role).or_default().push(SkillId(skill));
        }
        rows.into_iter()
            .map(|(id, title, company, start, end)| {
                Ok(UserRole {
                    id: UserRoleId(id),
                    title,
                    company,
                    span: span(start, end)?,
                    skills: skills.remove(&id).unwrap_or_default(),
                })
            })
            .collect()
    }

    async fn save(
        &self,
        user: UserId,
        role: &UserRole,
        projects: &[UserProject],
        profile: &[UserSkillInput],
        is_new: bool,
    ) -> Result<SkillMerge, RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        let saved = sqlx::query(
            "INSERT INTO user_roles (id, user_id, title, company, start_year, end_year)
             SELECT $1, $2, $3, $4, $5, $6
             WHERE $7 OR EXISTS (SELECT 1 FROM user_roles WHERE id = $1 AND user_id = $2)
             ON CONFLICT (id) DO UPDATE SET title = EXCLUDED.title, company = EXCLUDED.company,
                 start_year = EXCLUDED.start_year, end_year = EXCLUDED.end_year",
        )
        .bind(role.id.0)
        .bind(user.0)
        .bind(&role.title)
        .bind(&role.company)
        .bind(year_column(role.span.start))
        .bind(role.span.end.map(year_column))
        .bind(is_new)
        .execute(&mut *tx)
        .await?;
        if saved.rows_affected() == 0 {
            return Err(RepoError::NotFound("role"));
        }
        let skills: Vec<Uuid> = role.skills.iter().map(|s| s.0).collect();
        sqlx::query("DELETE FROM user_role_skills WHERE user_role_id = $1")
            .bind(role.id.0)
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "INSERT INTO user_role_skills (user_role_id, skill_id) SELECT $1, UNNEST($2::uuid[])",
        )
        .bind(role.id.0)
        .bind(&skills)
        .execute(&mut *tx)
        .await?;
        // Only a sent id of one of this role's own projects is an edit; any other is new.
        let sent: Vec<Uuid> = projects.iter().map(|p| p.id.0).collect();
        let own: Vec<Uuid> = sqlx::query_scalar(
            "SELECT id FROM user_projects WHERE user_role_id = $1 AND id = ANY($2)",
        )
        .bind(role.id.0)
        .bind(&sent)
        .fetch_all(&mut *tx)
        .await?;
        sqlx::query("DELETE FROM user_projects WHERE user_role_id = $1 AND id <> ALL($2)")
            .bind(role.id.0)
            .bind(&own)
            .execute(&mut *tx)
            .await?;
        for project in projects {
            let mut project = project.clone();
            if !own.contains(&project.id.0) {
                project.id = UserProjectId::new();
            }
            upsert(&mut tx, user, &project, true).await?;
        }
        let merged = merge(&mut tx, user, profile).await?;
        tx.commit().await?;
        Ok(merged)
    }

    async fn delete(&self, user: UserId, role: UserRoleId) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        // Its projects stay: the foreign key sets their role to NULL (side projects).
        sqlx::query("DELETE FROM user_roles WHERE id = $1 AND user_id = $2")
            .bind(role.0)
            .bind(user.0)
            .execute(&mut *tx)
            .await?;
        Ok(tx.commit().await?)
    }
}
