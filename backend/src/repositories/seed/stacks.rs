//! The seed's reference lists: home stack rows with their distances, and job titles.

use uuid::Uuid;

use super::files::SeedFiles;
use super::upsert::Tx;
use crate::domain::SkillId;
use crate::ports::RepoError;

/// The home stack rows in `STACK_TIERS.md` order, then the distances between them.
pub(super) async fn stacks(tx: &mut Tx, files: &SeedFiles) -> Result<(), RepoError> {
    let skill_of = |name: &str| files.skills.iter().find(|row| row.name == name);
    let names: Vec<&str> = files.stacks.iter().map(|row| row.stack.as_str()).collect();
    let skills: Vec<Option<Uuid>> = files
        .stacks
        .iter()
        .map(|row| row.language.as_deref().and_then(skill_of))
        .map(|row| row.map(|row| SkillId::from_graph_id(row.id).0))
        .collect();
    sqlx::query(
        "INSERT INTO stack_tiers (stack, language_skill_id, position)
         SELECT stack, skill, position::smallint
         FROM UNNEST($1::text[], $2::uuid[]) WITH ORDINALITY AS t(stack, skill, position)
         ON CONFLICT (stack) DO UPDATE SET language_skill_id = EXCLUDED.language_skill_id,
             position = EXCLUDED.position",
    )
    .bind(&names)
    .bind(&skills)
    .execute(&mut **tx)
    .await?;
    let from: Vec<&str> = files.distances.iter().map(|d| d.from.as_str()).collect();
    let to: Vec<&str> = files.distances.iter().map(|d| d.to.as_str()).collect();
    let distance: Vec<&str> = files
        .distances
        .iter()
        .map(|d| d.distance.as_str())
        .collect();
    sqlx::query(
        "INSERT INTO stack_distances (from_stack, to_language, distance)
         SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[])
         ON CONFLICT (from_stack, to_language) DO UPDATE SET distance = EXCLUDED.distance",
    )
    .bind(&from)
    .bind(&to)
    .bind(&distance)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// The job titles in file order.
pub(super) async fn job_titles(tx: &mut Tx, titles: &[String]) -> Result<(), RepoError> {
    sqlx::query(
        "INSERT INTO job_titles (title, position)
         SELECT title, position::smallint FROM UNNEST($1::text[]) WITH ORDINALITY AS j(title, position)
         ON CONFLICT (title) DO UPDATE SET position = EXCLUDED.position",
    )
    .bind(titles)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
