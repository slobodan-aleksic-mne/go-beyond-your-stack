//! The seed's reference lists: home stack rows with their distances, and job titles.

use uuid::Uuid;

use super::files::SeedFiles;
use super::upsert::Tx;
use crate::domain::SkillSource;
use crate::domain::stack_catalog::StackCatalog;
use crate::ports::RepoError;

/// The stack skills (with their parents and the relation to each) and the plan skills.
pub(super) async fn catalog_skills(tx: &mut Tx, catalog: &StackCatalog) -> Result<(), RepoError> {
    let nodes: Vec<_> = catalog.added_nodes().collect();
    let ids: Vec<Uuid> = nodes.iter().map(|n| n.id.0).collect();
    let names: Vec<&str> = nodes.iter().map(|n| n.name.as_str()).collect();
    let kinds: Vec<&str> = nodes.iter().map(|n| n.kind.as_str()).collect();
    let sources: Vec<&str> = nodes.iter().map(|n| n.source.as_str()).collect();
    let categories: Vec<Option<&str>> = nodes
        .iter()
        .map(|n| match n.source {
            SkillSource::Plan(category) => Some(category.as_str()),
            _ => None,
        })
        .collect();
    let parents: Vec<Option<Uuid>> = nodes.iter().map(|n| n.parent.map(|p| p.0)).collect();
    sqlx::query!(
        "INSERT INTO skills (id, name, kind, source, category, parent_id)
         SELECT * FROM UNNEST($1::uuid[], $2::text[], $3::text[], $4::text[], $5::text[],
                              $6::uuid[])
         ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name, kind = EXCLUDED.kind,
             category = EXCLUDED.category, parent_id = EXCLUDED.parent_id
         WHERE skills.source IN ('stack', 'plan')",
        &ids,
        &names as &[&str],
        &kinds as &[&str],
        &sources as &[&str],
        &categories as &[Option<&str>],
        &parents as &[Option<Uuid>]
    )
    .execute(&mut **tx)
    .await?;
    let kind_of = |id| catalog.nodes.iter().find(|n| n.id == id).map(|n| n.kind);
    let links: Vec<(Uuid, Uuid, &str)> = nodes
        .iter()
        .filter_map(|n| {
            let parent = n.parent?;
            Some((parent.0, n.id.0, kind_of(parent)?.link_to_child().as_str()))
        })
        .collect();
    sqlx::query!(
        "INSERT INTO skill_relations (from_skill_id, to_skill_id, kind)
         SELECT * FROM UNNEST($1::uuid[], $2::uuid[], $3::text[])
         ON CONFLICT (from_skill_id, to_skill_id) DO UPDATE SET kind = EXCLUDED.kind",
        &links.iter().map(|l| l.0).collect::<Vec<_>>(),
        &links.iter().map(|l| l.1).collect::<Vec<_>>(),
        &links.iter().map(|l| l.2).collect::<Vec<_>>() as &[&str]
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// The home stack rows in `STACK_TIERS.md` order, then the distances between them.
pub(super) async fn stacks(
    tx: &mut Tx,
    files: &SeedFiles,
    catalog: &StackCatalog,
) -> Result<(), RepoError> {
    let names: Vec<&str> = catalog.rows.iter().map(|row| row.name.as_str()).collect();
    let skills: Vec<Uuid> = catalog.rows.iter().map(|row| row.language.0).collect();
    sqlx::query!(
        "INSERT INTO stack_tiers (stack, language_skill_id, position)
         SELECT stack, skill, position::smallint
         FROM UNNEST($1::text[], $2::uuid[]) WITH ORDINALITY AS t(stack, skill, position)
         ON CONFLICT (stack) DO UPDATE SET language_skill_id = EXCLUDED.language_skill_id,
             position = EXCLUDED.position",
        &names as &[&str],
        &skills
    )
    .execute(&mut **tx)
    .await?;
    let from: Vec<&str> = files.distances.iter().map(|d| d.from.as_str()).collect();
    let to: Vec<&str> = files.distances.iter().map(|d| d.to.as_str()).collect();
    let distance: Vec<&str> = files
        .distances
        .iter()
        .map(|d| d.distance.as_str())
        .collect();
    sqlx::query!(
        "INSERT INTO stack_distances (from_stack, to_language, distance)
         SELECT * FROM UNNEST($1::text[], $2::text[], $3::text[])
         ON CONFLICT (from_stack, to_language) DO UPDATE SET distance = EXCLUDED.distance",
        &from as &[&str],
        &to as &[&str],
        &distance as &[&str]
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// The job titles in file order.
pub(super) async fn job_titles(tx: &mut Tx, titles: &[String]) -> Result<(), RepoError> {
    sqlx::query!(
        "INSERT INTO job_titles (title, position)
         SELECT title, position::smallint FROM UNNEST($1::text[]) WITH ORDINALITY AS j(title, position)
         ON CONFLICT (title) DO UPDATE SET position = EXCLUDED.position",
        titles
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}
