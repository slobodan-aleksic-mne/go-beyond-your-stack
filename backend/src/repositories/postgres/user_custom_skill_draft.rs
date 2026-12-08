//! `PgUserCustomSkillDraftRepository`: `user_custom_skill_drafts`. The gap item repository
//! reads the drafts its custom skills were added with through `by_ids`.

use std::collections::HashMap;

use async_trait::async_trait;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::begin_write;
use crate::domain::user_custom_skill_draft::{
    CustomDetails, CustomDraft, DraftPrerequisite, DraftSource,
};
use crate::domain::{SkillId, UserCustomSkillDraftId, UserId};
use crate::ports::{RepoError, UserCustomSkillDraftRepository};

/// Drafts in Postgres.
#[derive(Debug, Clone)]
pub struct PgUserCustomSkillDraftRepository {
    pool: PgPool,
}

impl PgUserCustomSkillDraftRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// A row as read.
struct DraftRow {
    id: Uuid,
    name: String,
    source: String,
    description: String,
    prerequisite_ids: Vec<Uuid>,
    prerequisite_names: Vec<String>,
    prerequisite_reasons: Vec<String>,
    hours: i16,
    transfer_note: String,
    checklist: Vec<String>,
}

/// The draft of a row; a source or hours the checks should have kept out is `Corrupt`.
fn draft(row: DraftRow) -> Result<CustomDraft, RepoError> {
    let corrupt = || RepoError::Corrupt(format!("custom skill draft {}", row.id));
    let prerequisites = (row.prerequisite_ids.into_iter())
        .zip(row.prerequisite_names)
        .zip(row.prerequisite_reasons)
        .map(|((id, name), reason)| DraftPrerequisite {
            skill_id: SkillId(id),
            name,
            reason,
        })
        .collect();
    Ok(CustomDraft {
        id: UserCustomSkillDraftId(row.id),
        name: row.name,
        source: DraftSource::parse(&row.source).ok_or_else(corrupt)?,
        details: CustomDetails {
            description: row.description,
            prerequisites,
            hours: u8::try_from(row.hours).ok().ok_or_else(corrupt)?,
            transfer_note: row.transfer_note,
            checklist: row.checklist,
        },
    })
}

/// The drafts `ids`, by id, read on `conn`.
pub(super) async fn by_ids(
    conn: &mut PgConnection,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, CustomDraft>, RepoError> {
    let rows = sqlx::query_as!(
        DraftRow,
        "SELECT id, name, source, description, prerequisite_ids, prerequisite_names,
             prerequisite_reasons, hours, transfer_note, checklist
         FROM user_custom_skill_drafts WHERE id = ANY($1)",
        ids
    )
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|row| draft(row).map(|d| (d.id.0, d)))
        .collect()
}

#[async_trait]
impl UserCustomSkillDraftRepository for PgUserCustomSkillDraftRepository {
    async fn get(
        &self,
        user: UserId,
        id: UserCustomSkillDraftId,
    ) -> Result<CustomDraft, RepoError> {
        let row = sqlx::query_as!(
            DraftRow,
            "SELECT id, name, source, description, prerequisite_ids, prerequisite_names,
                 prerequisite_reasons, hours, transfer_note, checklist
             FROM user_custom_skill_drafts WHERE id = $1 AND user_id = $2",
            id.0,
            user.0
        )
        .fetch_optional(&self.pool)
        .await?;
        draft(row.ok_or(RepoError::NotFound("draft"))?)
    }

    async fn save(&self, user: UserId, draft: &CustomDraft) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        if !insert(&mut tx, user, draft).await? {
            return Err(RepoError::Conflict("That draft is already stored.".into()));
        }
        tx.commit().await?;
        Ok(())
    }
}

/// Stores `d` for `user` on `conn` (a write transaction that holds the user's lock); `false`
/// when its id is already stored, which is left as it is: drafts never change.
pub(super) async fn insert(
    conn: &mut PgConnection,
    user: UserId,
    d: &CustomDraft,
) -> Result<bool, RepoError> {
    let p = &d.details.prerequisites;
    let ids: Vec<Uuid> = p.iter().map(|p| p.skill_id.0).collect();
    let names: Vec<&str> = p.iter().map(|p| p.name.as_str()).collect();
    let reasons: Vec<&str> = p.iter().map(|p| p.reason.as_str()).collect();
    let saved = sqlx::query!(
        "INSERT INTO user_custom_skill_drafts (id, user_id, name, source, description,
             prerequisite_ids, prerequisite_names, prerequisite_reasons, hours, transfer_note,
             checklist)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         ON CONFLICT (id) DO NOTHING",
        d.id.0,
        user.0,
        &d.name,
        d.source.as_str(),
        &d.details.description,
        &ids,
        &names as &[&str],
        &reasons as &[&str],
        i16::from(d.details.hours),
        &d.details.transfer_note,
        &d.details.checklist
    )
    .execute(conn)
    .await?;
    Ok(saved.rows_affected() == 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::user_custom_skill_draft::{DraftContext, template};

    /// A stored user.
    async fn stored_user(pool: &PgPool) -> UserId {
        let user = UserId::new();
        sqlx::query("INSERT INTO users (id, name) VALUES ($1, 'Mia')")
            .bind(user.0)
            .execute(pool)
            .await
            .unwrap();
        user
    }

    fn sample() -> CustomDraft {
        let ctx = DraftContext {
            target: "Elixir".into(),
            home: None,
            basics: Some((SkillId::new_custom(), "Elixir".into())),
        };
        CustomDraft {
            id: UserCustomSkillDraftId::new(),
            name: "Oban".into(),
            source: DraftSource::Ai,
            details: template("Oban", &ctx),
        }
    }

    #[sqlx::test]
    async fn a_draft_is_its_users_and_a_broken_row_is_corrupt(pool: PgPool) {
        let user = stored_user(&pool).await;
        let repo = PgUserCustomSkillDraftRepository::new(pool.clone());
        let draft = sample();
        repo.save(user, &draft).await.unwrap();
        assert_eq!(repo.get(user, draft.id).await.unwrap(), draft);
        let stranger = UserId::new();
        let missing = repo.get(stranger, draft.id).await;
        assert!(matches!(missing, Err(RepoError::NotFound("draft"))));
        let other = stored_user(&pool).await;
        let taken = repo.save(other, &draft).await;
        assert!(matches!(taken, Err(RepoError::Conflict(_))), "stored once");
        assert_eq!(repo.get(user, draft.id).await.unwrap(), draft, "unchanged");
        for sql in [
            "ALTER TABLE user_custom_skill_drafts DROP CONSTRAINT user_custom_skill_drafts_source_check",
            "UPDATE user_custom_skill_drafts SET source = 'graph'",
        ] {
            sqlx::query(sql).execute(&pool).await.unwrap();
        }
        let broken = repo.get(user, draft.id).await;
        assert!(matches!(broken, Err(RepoError::Corrupt(_))));
    }
}
