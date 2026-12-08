//! What users do share stays safe: AI text cached for everyone, the demo user, one browser's
//! cookie in two tabs, and a database from before profiles belonged to a browser.

use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::task::JoinSet;

use super::guard::someone;
use super::{CURRENT, SESSIONS};
use crate::api::user_gap_item::skill_id;
use crate::support::ana::ana_draft;
use crate::support::http::send_as;
use crate::support::in_memory::Store;
use crate::support::llm::Scripted;
use crate::support::{get, patch, pg_app, pg_app_with, post};

/// A new user with Ana's skills and the project `description`, with the AI's suggestion Redis
/// approved and a built path. Their URL.
async fn project(app: &Router, pool: &PgPool, description: &str) -> String {
    let created = post(app, "/api/v1/users", ana_draft(&Store::seeded())).await;
    let id = created.json()["userId"].as_str().unwrap().to_owned();
    let user = format!("/api/v1/users/{id}");
    let goal = json!({"type": "project", "description": description, "stackId": "elixir"});
    assert_eq!(post(app, format!("{user}/goals"), goal).await.status, 201);
    let redis = skill_id(pool, "Redis").await;
    let approve = json!({"status": "approved"});
    let reply = patch(app, format!("{user}/gap-items/{redis}"), approve).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.text);
    assert_eq!(
        post(app, format!("{user}/paths"), json!({})).await.status,
        201
    );
    user
}

#[sqlx::test(migrations = false)]
async fn a_private_project_never_reaches_text_cached_for_everyone(pool: PgPool) {
    let secret = "Payroll for the Acme layoffs";
    let reason = format!("{secret} needs a queue.");
    let llm = Arc::new(Scripted::new(Ok(json!({
        "skills": [{"name": "Redis", "reason": reason}]
    }))));
    let app = pg_app_with(&pool, llm.clone()).await;
    let user = project(&app, &pool, secret).await;
    let gap = get(app.clone(), &format!("{user}/gap-items")).await.json();
    assert!(gap.to_string().contains(secret), "her own page shows it");
    let before = llm.calls();
    let step = format!("{user}/skills/{}", skill_id(&pool, "Redis").await);
    get(app.clone(), &format!("{step}/contents")).await;
    get(app.clone(), &format!("{step}/quizzes")).await;
    for kind in ["home", "example", "mistakes"] {
        post(&app, format!("{step}/explanations"), json!({"kind": kind})).await;
    }
    let asked = &llm.asked()[before..];
    assert_eq!(asked.len(), 5, "notes, quiz and three explanations");
    for request in asked {
        assert!(!request.user.contains("Acme"), "{}", request.user);
    }
}

#[sqlx::test(migrations = false)]
async fn one_browser_signing_in_twice_at_once_has_one_session(pool: PgPool) {
    let app = pg_app(&pool).await;
    let (mia, cookie) = someone(&app, "Mia").await;
    let work = send_as(
        &app,
        &cookie,
        "POST",
        "/api/v1/users",
        Some(json!({"name": "Work"})),
    )
    .await;
    let ids = [json!(mia.rsplit('/').next()), work.json()["userId"].clone()];
    let mut all = JoinSet::new();
    for id in ids.iter().cycle().take(6) {
        let (app, cookie, id) = (app.clone(), cookie.clone(), id.clone());
        all.spawn(async move {
            let body = Some(json!({ "userId": id }));
            send_as(&app, &cookie, "POST", SESSIONS, body).await.status
        });
    }
    for status in all.join_all().await {
        assert!(status == 201 || status == 409, "{status}");
    }
    let open = "SELECT count(*) FROM sessions WHERE ended_at IS NULL";
    let open: i64 = sqlx::query_scalar(open).fetch_one(&pool).await.unwrap();
    assert_eq!(open, 1);
    let session = send_as(&app, &cookie, "GET", CURRENT, None).await.json();
    assert_eq!(session["profiles"].as_array().unwrap().len(), 2);
}

#[sqlx::test(migrations = false)]
async fn the_demo_opened_by_several_at_once_works_for_each(pool: PgPool) {
    let app = pg_app(&pool).await;
    let mut all = JoinSet::new();
    for _ in 0..3 {
        let app = app.clone();
        all.spawn(async move {
            let body = Some(json!({"demo": true}));
            send_as(&app, "none=1", "POST", SESSIONS, body).await
        });
    }
    for reply in all.join_all().await {
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text);
        assert_eq!(reply.json()["signedIn"], true);
        assert_eq!(reply.headers["cache-control"], "no-store");
    }
}

#[sqlx::test(migrations = false)]
async fn a_database_from_before_still_opens_the_demo(pool: PgPool) {
    sqlx::migrate!().run_to(6, &pool).await.unwrap();
    // Ana made a custom skill, and it is a step of somebody else's path.
    sqlx::raw_sql(
        "INSERT INTO users (id, name) VALUES ('01930000-0000-7000-8000-000000000a0a', 'Ana'),
             ('01930000-0000-7000-8000-000000000b0b', 'Mia');
         INSERT INTO sessions (id, user_id) SELECT id, id FROM users;
         INSERT INTO skills (id, name, source, created_by) VALUES
             ('01930000-0000-7000-8000-000000000c0c', 'Oban', 'custom',
              '01930000-0000-7000-8000-000000000a0a');
         INSERT INTO user_goals (id, user_id, kind, title, stack_id) VALUES
             ('01930000-0000-7000-8000-000000000d0d', '01930000-0000-7000-8000-000000000b0b',
              'stack', 'Elixir / Phoenix', 'elixir');
         INSERT INTO user_paths (id, user_id, user_goal_id, number, reason, order_source) VALUES
             ('01930000-0000-7000-8000-000000000e0e', '01930000-0000-7000-8000-000000000b0b',
              '01930000-0000-7000-8000-000000000d0d', 1, 'first', 'graph');
         INSERT INTO user_path_steps (user_path_id, position, skill_id, target_level, tier, hours)
             VALUES ('01930000-0000-7000-8000-000000000e0e', 1,
                     '01930000-0000-7000-8000-000000000c0c', 3, 2, 4);",
    )
    .execute(&pool)
    .await
    .unwrap();
    let app = pg_app(&pool).await;
    let first = get(app.clone(), CURRENT).await.json();
    assert_eq!(first["profiles"], json!([]), "nobody is signed in as them");
    let demo = post(&app, SESSIONS, json!({"demo": true})).await;
    assert_eq!(demo.status, StatusCode::CREATED, "{}", demo.text);
    let names: Vec<Value> = (demo.json()["profiles"].as_array().unwrap().iter())
        .map(|p| p["name"].clone())
        .collect();
    assert_eq!(names, ["Ana"]);
}
