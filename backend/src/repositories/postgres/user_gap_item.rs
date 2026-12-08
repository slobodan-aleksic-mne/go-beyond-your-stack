//! `PgUserGapItemRepository`: `user_gap_items`. An edit on a built path saves the next path
//! version in the same transaction.

use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

mod suggestion;

use super::begin_write;
use super::user_custom_skill_draft::{by_ids, insert};
use super::user_goal::{finish_in, own_goal};
use super::user_path::{check_version, insert_version};
use crate::domain::project_skill::ProjectSkill;
use crate::domain::stack_plan::edits::{AddedSkill, GapEdit, GapEdits};
use crate::domain::{NewPath, SkillId, UserGoalId, UserId};
use crate::ports::{RepoError, UserGapItemRepository};

/// Gap edits in Postgres.
#[derive(Debug, Clone)]
pub struct PgUserGapItemRepository {
    pool: PgPool,
}

impl PgUserGapItemRepository {
    /// A repository over `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserGapItemRepository for PgUserGapItemRepository {
    async fn edits(&self, goal: UserGoalId) -> Result<GapEdits, RepoError> {
        let mut conn = self.pool.acquire().await?;
        let rows = sqlx::query!(
            "SELECT g.skill_id, s.name, g.status, g.after_capstone, g.user_custom_skill_draft_id,
                 CASE WHEN g.source IN ('ai', 'fallback') THEN g.reason END AS suggested_for
             FROM user_gap_items g JOIN skills s ON s.id = g.skill_id
             WHERE g.user_goal_id = $1 AND g.status IN ('removed', 'approved')
             ORDER BY g.created_at, g.id",
            goal.0
        )
        .fetch_all(&mut *conn)
        .await?;
        let ids: Vec<Uuid> = (rows.iter())
            .filter_map(|r| r.user_custom_skill_draft_id)
            .collect();
        let mut drafts = by_ids(&mut conn, &ids).await?;
        let mut edits = GapEdits::default();
        for row in rows {
            if row.status == "removed" {
                edits.removed.push(SkillId(row.skill_id));
            } else {
                edits.added.push(AddedSkill {
                    skill_id: SkillId(row.skill_id),
                    name: row.name,
                    after_capstone: row.after_capstone,
                    reason: row.suggested_for,
                    custom: (row.user_custom_skill_draft_id).and_then(|id| drafts.remove(&id)),
                });
            }
        }
        Ok(edits)
    }

    async fn suggestions(&self, goal: UserGoalId) -> Result<Vec<ProjectSkill>, RepoError> {
        suggestion::list(&self.pool, goal).await
    }

    async fn save(
        &self,
        user: UserId,
        goal: UserGoalId,
        edits: &[GapEdit],
        path: Option<&NewPath>,
        expected: u32,
    ) -> Result<(), RepoError> {
        let mut tx = begin_write(&self.pool, user).await?;
        own_goal(&mut tx, user, goal).await?;
        check_version(&mut tx, goal, expected).await?;
        for edit in edits {
            let (skill, status, source, after, draft) = match edit {
                GapEdit::Restore(skill) => {
                    // A restored plan skill is back in its place: it has no row.
                    sqlx::query!(
                        "DELETE FROM user_gap_items WHERE user_goal_id = $1 AND skill_id = $2",
                        goal.0,
                        skill.0
                    )
                    .execute(&mut *tx)
                    .await?;
                    continue;
                }
                GapEdit::Remove(skill) => (*skill, "removed", "graph", false, None),
                GapEdit::Review(skill, to) => (*skill, to.as_str(), "user", false, None),
                GapEdit::Add(added) => {
                    // A new or edited draft is stored with the skill; a stored one is kept.
                    if let Some(custom) = &added.custom {
                        insert(&mut tx, user, custom).await?;
                    }
                    let draft = added.custom.as_ref().map(|d| d.id.0);
                    (
                        added.skill_id,
                        "approved",
                        "user",
                        added.after_capstone,
                        draft,
                    )
                }
            };
            // Re-adding a removed skill (or removing an added one) updates its one row and keeps
            // where it came from; a suggestion always stays one. The clock time (not
            // the transaction's) keeps parents before the skill they were saved with.
            sqlx::query!(
                "INSERT INTO user_gap_items (id, user_goal_id, skill_id, target_level, status, source,
                     after_capstone, user_custom_skill_draft_id, created_at)
                 VALUES ($1, $2, $3, 3, $4, $5, $6, $7, clock_timestamp())
                 ON CONFLICT (user_goal_id, skill_id) DO UPDATE SET status = EXCLUDED.status,
                     source = CASE WHEN EXCLUDED.status = 'removed' OR user_gap_items.source IN ('ai', 'fallback')
                         THEN user_gap_items.source ELSE EXCLUDED.source END,
                     after_capstone = EXCLUDED.after_capstone,
                     user_custom_skill_draft_id = COALESCE(EXCLUDED.user_custom_skill_draft_id,
                         user_gap_items.user_custom_skill_draft_id),
                     created_at = EXCLUDED.created_at",
                Uuid::now_v7(),
                goal.0,
                skill.0,
                status,
                source,
                after,
                draft
            )
            .execute(&mut *tx)
            .await?;
        }
        if let Some(path) = path {
            insert_version(&mut tx, user, goal, path, expected).await?;
            if let Some(finish) = &path.finish {
                finish_in(&mut tx, user, goal, finish.project.as_ref()).await?;
            }
        }
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::UserPathRepository;
    use crate::repositories::postgres::PgUserPathRepository;
    use crate::repositories::postgres::testing::{journey, path};

    /// The stored source of the goal's one gap row.
    async fn source(pool: &PgPool) -> String {
        sqlx::query_scalar("SELECT source FROM user_gap_items")
            .fetch_one(pool)
            .await
            .unwrap()
    }

    #[sqlx::test]
    async fn edits_update_one_row_per_skill_and_save_the_next_version(pool: PgPool) {
        let (user, goal, skill) = journey(&pool).await;
        let repo = PgUserGapItemRepository::new(pool.clone());
        let remove = [GapEdit::Remove(skill)];
        repo.save(user, goal, &remove, None, 0).await.unwrap();
        assert_eq!(repo.edits(goal).await.unwrap().removed, [skill]);
        let add = GapEdit::Add(Box::new(AddedSkill {
            skill_id: skill,
            name: String::new(),
            after_capstone: true,
            reason: None,
            custom: None,
        }));
        repo.save(user, goal, &[add], Some(&path(skill)), 0)
            .await
            .unwrap();
        let edits = repo.edits(goal).await.unwrap();
        assert_eq!(edits.removed, Vec::<SkillId>::new());
        assert_eq!(
            (edits.added[0].name.as_str(), edits.added[0].after_capstone),
            ("Ecto", true)
        );
        assert_eq!(source(&pool).await, "user");
        let paths = PgUserPathRepository::new(pool.clone());
        assert_eq!(paths.list(goal).await.unwrap().len(), 1);
        let stale = repo.save(user, goal, &remove, Some(&path(skill)), 0).await;
        assert!(
            matches!(stale, Err(RepoError::Conflict(_))),
            "version 1 was saved meanwhile"
        );
        assert_eq!(
            repo.edits(goal).await.unwrap().removed,
            Vec::<SkillId>::new(),
            "rolled back"
        );
        let unbuilt = repo.save(user, goal, &remove, None, 0).await;
        assert!(
            matches!(unbuilt, Err(RepoError::Conflict(_))),
            "the path was built meanwhile"
        );
        repo.save(user, goal, &remove, None, 1).await.unwrap();
        assert_eq!(
            source(&pool).await,
            "user",
            "a removed added skill keeps where it came from"
        );
        repo.save(user, goal, &[GapEdit::Restore(skill)], None, 1)
            .await
            .unwrap();
        assert_eq!(repo.edits(goal).await.unwrap(), GapEdits::default());
        let stranger = repo.save(UserId::new(), goal, &remove, None, 1).await;
        assert!(matches!(stranger, Err(RepoError::NotFound(_))));
        sqlx::query("UPDATE user_goals SET active = false WHERE id = $1")
            .bind(goal.0)
            .execute(&pool)
            .await
            .unwrap();
        let switched = repo.save(user, goal, &remove, None, 1).await;
        assert!(
            matches!(switched, Err(RepoError::Conflict(_))),
            "the goal was switched meanwhile"
        );
    }
}
