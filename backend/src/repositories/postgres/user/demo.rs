//! Resetting the demo profile: Ana as AGENTS.md "Demo data" describes her.

use sqlx::PgPool;

use super::{begin_timed, insert};
use crate::domain::demo::{ANA, ANA_HOME_STACK, ANA_NAME, ANA_SKILLS};
use crate::domain::{User, UserSettings};
use crate::ports::RepoError;

/// Deletes Ana and everything she owns, then stores her again with her skills.
pub(super) async fn reset(pool: &PgPool) -> Result<(), RepoError> {
    let mut tx = begin_timed(pool).await?;
    sqlx::query!("SELECT id FROM users WHERE id = $1 FOR UPDATE", ANA.0)
        .fetch_optional(&mut *tx)
        .await?;
    // Her goals go first, with their paths: a step may name a custom skill, which leaves with her.
    sqlx::query!("DELETE FROM user_goals WHERE user_id = $1", ANA.0)
        .execute(&mut *tx)
        .await?;
    // Deleting cascades to everything else Ana owns, so the demo always starts the same way.
    sqlx::query!("DELETE FROM users WHERE id = $1", ANA.0)
        .execute(&mut *tx)
        .await?;
    let ana = User {
        id: ANA,
        name: ANA_NAME.into(),
        home_stack: Some(ANA_HOME_STACK.into()),
    };
    insert(&mut tx, &ana, &UserSettings::default()).await?;
    let names: Vec<&str> = ANA_SKILLS.iter().map(|s| s.0).collect();
    let levels: Vec<i16> = ANA_SKILLS.iter().map(|s| i16::from(s.1)).collect();
    let years: Vec<i16> = ANA_SKILLS.iter().map(|s| i16::from(s.2)).collect();
    sqlx::query!(
        "INSERT INTO user_skills (user_id, skill_id, level, years, added_at)
         SELECT $1, s.id, d.level, d.years, now() + position * interval '1 microsecond'
         FROM UNNEST($2::text[], $3::smallint[], $4::smallint[]) WITH ORDINALITY
              AS d(name, level, years, position)
         JOIN skills s ON lower(s.name) = lower(d.name) AND s.source <> 'custom'
         ORDER BY d.position",
        ANA.0,
        &names as &[&str],
        &levels,
        &years
    )
    .execute(&mut *tx)
    .await?;
    Ok(tx.commit().await?)
}
