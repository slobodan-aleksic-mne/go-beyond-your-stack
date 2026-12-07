//! Several requests for one user at the same moment, against Postgres: one wins, the others are
//! told (409) or change nothing, and nothing is lost, doubled or half written.

use axum::Router;
use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::task::JoinSet;

use crate::api::skill_checklist_item::mark_done;
use crate::api::user_gap_item::{ana_elixir, skill_id};
use crate::support::ana::new_user;
use crate::support::{get, pg_app, post, put};

/// Sends every body to `url` at once; the answers' statuses, sorted.
async fn at_once(app: &Router, url: &str, bodies: Vec<Value>) -> Vec<StatusCode> {
    let mut all = JoinSet::new();
    for body in bodies {
        let (app, url) = (app.clone(), url.to_owned());
        all.spawn(async move { post(&app, url, body).await.status });
    }
    let mut statuses = all.join_all().await;
    statuses.sort();
    statuses
}

/// How many rows `sql` counts.
async fn count(pool: &PgPool, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

/// One success, the rest conflicts.
fn one_wins(statuses: &[StatusCode]) {
    assert_eq!(statuses[0], StatusCode::CREATED, "{statuses:?}");
    let rest = &statuses[1..];
    assert!(
        rest.iter().all(|s| *s == StatusCode::CONFLICT),
        "{statuses:?}"
    );
}

#[sqlx::test(migrations = false)]
async fn one_path_is_built_and_one_of_many_edits_saves_the_next_version(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let paths = format!("{user}/paths");
    one_wins(&at_once(&app, &paths, vec![json!({}); 5]).await);
    assert_eq!(count(&pool, "SELECT count(*) FROM user_paths").await, 1);
    // Five tabs add five skills to the version they all look at.
    let mut adds = Vec::new();
    for name in ["Kubernetes", "Redis", "Docker", "REST API", "GraphQL"] {
        let id = skill_id(&pool, name).await;
        adds.push(json!({"skillId": id, "expectedVersion": 1}));
    }
    one_wins(&at_once(&app, &format!("{user}/gap-items"), adds).await);
    assert_eq!(count(&pool, "SELECT count(*) FROM user_paths").await, 2);
    let added = "SELECT count(*) FROM user_gap_items";
    assert_eq!(count(&pool, added).await, 1, "a refused edit wrote nothing");
    let steps =
        "SELECT count(*) FROM user_path_steps GROUP BY user_path_id ORDER BY 1 DESC LIMIT 1";
    assert_eq!(count(&pool, steps).await, 10, "the new version is complete");
}

#[sqlx::test(migrations = false)]
async fn one_goal_is_active_and_the_same_project_is_stored_once(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = new_user(&app, "Mia").await;
    let goals = format!("{user}/goals");
    let stacks = ["rust", "go", "elixir", "kotlin"];
    let choices = stacks.map(|s| json!({"type": "stack", "stackId": s}));
    let statuses = at_once(&app, &goals, choices.to_vec()).await;
    assert!(statuses.iter().all(StatusCode::is_success), "{statuses:?}");
    let active = "SELECT count(*) FROM user_goals WHERE active";
    assert_eq!(count(&pool, active).await, 1);
    let project = json!({"type": "project", "description": "A live chat", "stackId": "elixir"});
    let statuses = at_once(&app, &goals, vec![project; 4]).await;
    assert!(statuses.iter().all(StatusCode::is_success), "{statuses:?}");
    let projects = "SELECT count(*) FROM user_goals WHERE kind = 'project'";
    assert_eq!(count(&pool, projects).await, 1);
    let suggested = "SELECT count(*) FROM user_gap_items";
    assert_eq!(count(&pool, suggested).await, 2, "its suggestions once");
    assert_eq!(count(&pool, active).await, 1);
}

#[sqlx::test(migrations = false)]
async fn a_step_finished_twice_at_once_counts_once(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = new_user(&app, "Mia").await;
    let role = json!({"type": "role", "roleId": "Game Developer", "stackId": "rust-lang"});
    post(&app, format!("{user}/goals"), role).await;
    let path = post(&app, format!("{user}/paths"), json!({})).await.json();
    let steps: Vec<String> = (path["timeline"].as_array().unwrap().iter())
        .filter(|i| i["isStep"] == true)
        .map(|i| i["id"].as_str().unwrap().to_owned())
        .collect();
    let (last, rest) = steps.split_last().unwrap();
    for id in rest {
        assert_eq!(mark_done(&app, &user, id).await, StatusCode::CREATED);
    }
    for item in 0..3 {
        let url = format!("{user}/skills/{last}/checklist-items/{item}");
        put(&app, url, json!({"isDone": true})).await;
    }
    let url = format!("{user}/skills/{last}/completions");
    let statuses = at_once(&app, &url, vec![json!({}); 5]).await;
    assert!(statuses.iter().all(StatusCode::is_success), "{statuses:?}");
    let projects = get(app, &format!("{user}/projects")).await.json();
    let saved = projects["items"].as_array().unwrap().len();
    assert_eq!(saved, 1, "the finished goal joins the profile once");
}
