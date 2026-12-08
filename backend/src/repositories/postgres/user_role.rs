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
use crate::ports::{RepoError, Save, UserRoleRepository};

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

#[async_trait]
impl UserRoleRepository for PgUserRoleRepository {
    async fn list(&self, user: UserId) -> Result<Vec<UserRole>, RepoError> {
        let rows = sqlx::query!(
            "SELECT id, title, company, start_year, end_year FROM user_roles
             WHERE user_id = $1 ORDER BY id",
            user.0
        )
        .fetch_all(&self.pool)
        .await?;
        let links = sqlx::query!(
            "SELECT rs.user_role_id, rs.skill_id FROM user_role_skills rs
             JOIN user_roles r ON r.id = rs.user_role_id WHERE r.user_id = $1",
            user.0
        )
        .fetch_all(&self.pool)
        .await?;
        let mut skills: HashMap<Uuid, Vec<SkillId>> = HashMap::new();
        for link in links {
            (skills.entry(link.user_role_id).or_default()).push(SkillId(link.skill_id));
        }
        rows.into_iter()
            .map(|row| {
                Ok(UserRole {
                    id: UserRoleId(row.id),
                    title: row.title,
                    company: row.company,
                    span: span(row.start_year, row.end_year)?,
                    skills: skills.remove(&row.id).unwrap_or_default(),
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
        save: Save,
    ) -> Result<SkillMerge, RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        let saved = sqlx::query!(
            "INSERT INTO user_roles (id, user_id, title, company, start_year, end_year)
             SELECT $1, $2, $3, $4, $5, $6
             WHERE $7 OR EXISTS (SELECT 1 FROM user_roles WHERE id = $1 AND user_id = $2)
             ON CONFLICT (id) DO UPDATE SET title = EXCLUDED.title, company = EXCLUDED.company,
                 start_year = EXCLUDED.start_year, end_year = EXCLUDED.end_year",
            role.id.0,
            user.0,
            &role.title,
            &role.company,
            year_column(role.span.start),
            role.span.end.map(year_column),
            save == Save::New
        )
        .execute(&mut *tx)
        .await?;
        if saved.rows_affected() == 0 {
            return Err(RepoError::NotFound("role"));
        }
        let skills: Vec<Uuid> = role.skills.iter().map(|s| s.0).collect();
        sqlx::query!(
            "DELETE FROM user_role_skills WHERE user_role_id = $1",
            role.id.0
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!(
            "INSERT INTO user_role_skills (user_role_id, skill_id) SELECT $1, UNNEST($2::uuid[])",
            role.id.0,
            &skills
        )
        .execute(&mut *tx)
        .await?;
        // Only a sent id of one of this role's own projects is an edit; any other is new.
        let sent: Vec<Uuid> = projects.iter().map(|p| p.id.0).collect();
        let own: Vec<Uuid> = sqlx::query_scalar!(
            "SELECT id FROM user_projects WHERE user_role_id = $1 AND id = ANY($2)",
            role.id.0,
            &sent
        )
        .fetch_all(&mut *tx)
        .await?;
        sqlx::query!(
            "DELETE FROM user_projects WHERE user_role_id = $1 AND id <> ALL($2)",
            role.id.0,
            &own
        )
        .execute(&mut *tx)
        .await?;
        for project in projects {
            let mut project = project.clone();
            if !own.contains(&project.id.0) {
                project.id = UserProjectId::new();
            }
            upsert(&mut tx, user, &project, Save::New).await?;
        }
        let merged = merge(&mut tx, user, profile).await?;
        tx.commit().await?;
        Ok(merged)
    }

    async fn delete(&self, user: UserId, role: UserRoleId) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        // Its projects stay: the foreign key sets their role to NULL (side projects).
        sqlx::query!(
            "DELETE FROM user_roles WHERE id = $1 AND user_id = $2",
            role.0,
            user.0
        )
        .execute(&mut *tx)
        .await?;
        Ok(tx.commit().await?)
    }
}
