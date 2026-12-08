//! Writes the seed in one transaction under an advisory lock, so two instances starting together
//! never seed at the same time, and running it again changes nothing.

use std::path::Path;

use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::files::SeedFiles;
use super::stacks::{catalog_skills, job_titles, stacks};
use crate::domain::graph;
use crate::ports::RepoError;

/// What one run wrote (or confirmed), for the startup log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedReport {
    /// Graph skills.
    pub skills: usize,
    /// Parent links stored as relations.
    pub relations: usize,
    /// Home stack rows.
    pub stacks: usize,
    /// Distances between stacks.
    pub distances: usize,
    /// Job titles.
    pub job_titles: usize,
    /// Stack and plan skills (Rust, Axum, "Cargo", capstones).
    pub catalog_skills: usize,
    /// Graph ids stored with no parent because their parent is not in `skills.json`.
    pub dangling: Vec<i32>,
}

/// The seed's one transaction.
pub(super) type Tx = Transaction<'static, Postgres>;

/// Reads `dir`, checks the files against each other, then upserts everything.
pub async fn run(pool: &PgPool, dir: &Path) -> Result<SeedReport, RepoError> {
    let files = SeedFiles::load(dir)?;
    let (graph, catalog) = files.catalog()?;
    for id in &graph.dangling {
        tracing::warn!(graph_id = id, "parent missing; stored without one");
    }
    let mut tx = pool.begin().await?;
    // No lock_timeout here: a second instance must wait for the first one's seed, not fail.
    sqlx::query("SET LOCAL statement_timeout = '30s'")
        .execute(&mut *tx)
        .await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('seed-skills'))")
        .execute(&mut *tx)
        .await?;
    skills(&mut tx, &graph).await?;
    relations(&mut tx, &graph).await?;
    catalog_skills(&mut tx, &catalog).await?;
    stacks(&mut tx, &files, &catalog).await?;
    job_titles(&mut tx, &files.job_titles).await?;
    tx.commit().await?;
    let report = SeedReport {
        skills: graph.skills.len(),
        relations: graph.relations.len(),
        stacks: files.stacks.len(),
        distances: files.distances.len(),
        job_titles: files.job_titles.len(),
        catalog_skills: catalog.added_nodes().count(),
        dangling: graph.dangling,
    };
    tracing::info!(?report, "seeded");
    Ok(report)
}

/// Graph rows first without parents, then the parents, so the order of rows never matters.
async fn skills(tx: &mut Tx, graph: &graph::Graph) -> Result<(), RepoError> {
    let skills = &graph.skills;
    let ids: Vec<Uuid> = skills.iter().map(|s| s.id.0).collect();
    let names: Vec<&str> = skills.iter().map(|s| s.name.as_str()).collect();
    let kinds: Vec<&str> = skills.iter().map(|s| s.kind.as_str()).collect();
    let graph_ids: Vec<i32> = skills.iter().map(|s| s.graph_id).collect();
    let parent_graph_ids: Vec<Option<i32>> = skills.iter().map(|s| s.parent_graph_id).collect();
    let parents: Vec<Option<Uuid>> = skills.iter().map(|s| s.parent_id.map(|p| p.0)).collect();
    sqlx::query!(
        "INSERT INTO skills (id, name, kind, source, graph_id, parent_graph_id)
         SELECT id, name, kind, 'graph', graph_id, parent_graph_id
         FROM UNNEST($1::uuid[], $2::text[], $3::text[], $4::int[], $5::int[])
              AS s(id, name, kind, graph_id, parent_graph_id)
         ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name, kind = EXCLUDED.kind,
             graph_id = EXCLUDED.graph_id, parent_graph_id = EXCLUDED.parent_graph_id
         WHERE skills.source = 'graph'",
        &ids,
        &names as &[&str],
        &kinds as &[&str],
        &graph_ids,
        &parent_graph_ids as &[Option<i32>]
    )
    .execute(&mut **tx)
    .await?;
    sqlx::query!(
        "UPDATE skills SET parent_id = p.parent_id
         FROM UNNEST($1::uuid[], $2::uuid[]) AS p(id, parent_id)
         WHERE skills.id = p.id AND skills.source = 'graph'",
        &ids,
        &parents as &[Option<Uuid>]
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// One relation per parent link; a changed kind is updated, and a graph link the files no
/// longer have (a reversal added later) is removed, so the old direction never stays behind.
async fn relations(tx: &mut Tx, graph: &graph::Graph) -> Result<(), RepoError> {
    let from: Vec<Uuid> = graph.relations.iter().map(|r| r.from.0).collect();
    let to: Vec<Uuid> = graph.relations.iter().map(|r| r.to.0).collect();
    let kinds: Vec<&str> = graph.relations.iter().map(|r| r.kind.as_str()).collect();
    sqlx::query!(
        "DELETE FROM skill_relations r
         USING skills a, skills b
         WHERE a.id = r.from_skill_id AND b.id = r.to_skill_id
           AND a.source = 'graph' AND b.source = 'graph'
           AND (r.from_skill_id, r.to_skill_id) NOT IN
               (SELECT * FROM UNNEST($1::uuid[], $2::uuid[]))",
        &from,
        &to
    )
    .execute(&mut **tx)
    .await?;
    sqlx::query!(
        "INSERT INTO skill_relations (from_skill_id, to_skill_id, kind)
         SELECT * FROM UNNEST($1::uuid[], $2::uuid[], $3::text[])
         ON CONFLICT (from_skill_id, to_skill_id) DO UPDATE SET kind = EXCLUDED.kind",
        &from,
        &to,
        &kinds as &[&str]
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::files::tests::seed_dir_with;
    use super::*;
    use crate::domain::SkillId;

    async fn parent_of(pool: &PgPool, name: &str) -> Option<String> {
        sqlx::query_scalar(
            "SELECT p.name FROM skills s LEFT JOIN skills p ON p.id = s.parent_id WHERE s.name = $1",
        )
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap()
    }

    async fn count(pool: &PgPool, query: &'static str) -> i64 {
        sqlx::query_scalar(query).fetch_one(pool).await.unwrap()
    }

    #[sqlx::test]
    async fn seeds_the_real_files_and_a_second_run_changes_nothing(pool: PgPool) {
        let dir = seed_dir_with(&[]);
        let first = run(&pool, &dir).await.unwrap();
        let custom = SkillId::new_custom();
        sqlx::query("INSERT INTO skills (id, name, source) VALUES ($1, 'My tool', 'custom')")
            .bind(custom.0)
            .execute(&pool)
            .await
            .unwrap();
        let second = run(&pool, &dir).await.unwrap();

        assert_eq!(first, second);
        assert_eq!(
            (first.skills, first.stacks, first.job_titles),
            (100, 16, 21)
        );
        assert_eq!(first.dangling, Vec::<i32>::new());
        let all = 101 + i64::try_from(first.catalog_skills).unwrap();
        assert_eq!(count(&pool, "SELECT count(*) FROM skills").await, all);
        assert_eq!(parent_of(&pool, "Axum").await.as_deref(), Some("Rust"));
        assert_eq!(
            count(&pool, "SELECT count(*) FROM skill_relations").await,
            i64::try_from(first.relations).unwrap() + 6,
            "and one per framework the graph lacks (Gin, Ktor, Axum, Ring, Phoenix, ASP.NET Core)"
        );
        assert_eq!(
            count(&pool, "SELECT count(*) FROM stack_distances").await,
            i64::try_from(first.distances).unwrap()
        );
        assert_eq!(parent_of(&pool, "Django").await.as_deref(), Some("Python"));
        assert_eq!(parent_of(&pool, "Kotlin").await, None);
        assert_eq!(parent_of(&pool, "Android").await.as_deref(), Some("Kotlin"));
        let kind: String = sqlx::query_scalar("SELECT kind FROM skills WHERE name = 'Golang'")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(kind, "language");
        let go: Option<Uuid> =
            sqlx::query_scalar("SELECT language_skill_id FROM stack_tiers WHERE stack = 'Go'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(go.is_some());
        let rust: Option<Uuid> =
            sqlx::query_scalar("SELECT language_skill_id FROM stack_tiers WHERE position = 13")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(rust.is_some(), "Rust is a stack skill the graph lacks");
    }

    #[sqlx::test]
    async fn reordered_lists_and_a_new_reversal_seed_cleanly(pool: PgPool) {
        run(&pool, &seed_dir_with(&[])).await.unwrap();
        // Positions swap (deferred unique), and Django under Python is turned round.
        let mut titles: Vec<String> =
            serde_json::from_str(include_str!("../../../seed/job_titles.json")).unwrap();
        titles.reverse();
        let mut kinds: serde_json::Value =
            serde_json::from_str(include_str!("../../../seed/skill_kinds.json")).unwrap();
        let reversal = serde_json::json!({"parent": "Python", "child": "Django"});
        kinds["reversed"].as_array_mut().unwrap().push(reversal);
        let titles = serde_json::to_string(&titles).unwrap();
        let kinds = serde_json::to_string(&kinds).unwrap();
        let dir = seed_dir_with(&[("job_titles.json", &titles), ("skill_kinds.json", &kinds)]);
        run(&pool, &dir).await.unwrap();

        let first: String = sqlx::query_scalar("SELECT title FROM job_titles WHERE position = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(first, "Tech Lead");
        assert_eq!(parent_of(&pool, "Python").await.as_deref(), Some("Django"));
        let old: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM skill_relations r JOIN skills a ON a.id = r.from_skill_id
             JOIN skills b ON b.id = r.to_skill_id WHERE a.name = 'Python' AND b.name = 'Django'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(old, 0, "the old Python → Django link is gone");
    }

    #[sqlx::test]
    async fn a_missing_parent_is_stored_as_no_parent(pool: PgPool) {
        let mut skills: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../../seed/skills.json")).unwrap();
        skills.push(serde_json::json!({"id": 5000, "name": "Orphan", "parent_id": 4999}));
        let dir = seed_dir_with(&[("skills.json", &serde_json::to_string(&skills).unwrap())]);
        let report = run(&pool, &dir).await.unwrap();
        assert_eq!(report.dangling, vec![5000]);
        assert_eq!(parent_of(&pool, "Orphan").await, None);
    }

    #[sqlx::test]
    async fn contradicting_or_missing_files_write_nothing(pool: PgPool) {
        let kinds = include_str!("../../../seed/skill_kinds.json").replace("\"CSS\"", "\"Cobol\"");
        let error = run(&pool, &seed_dir_with(&[("skill_kinds.json", &kinds)]))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("Cobol"));
        assert!(run(&pool, Path::new("/no/such/seed")).await.is_err());
        assert_eq!(count(&pool, "SELECT count(*) FROM skills").await, 0);
    }
}
