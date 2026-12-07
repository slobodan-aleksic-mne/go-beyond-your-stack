//! Route 51, `…/skills/{skill_id}/contents`: a step's notes, written once by the AI and cached,
//! or the labelled template when it is off or fails, with a code comparison from what the user
//! knows.

use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use backend::domain::skill_content::AiNotes;
use backend::ports::{ContentKey, LlmError, RepoError, SkillContentRepository};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::api::skill_checklist_item::mark_done;
use crate::api::user_gap_item::{ana_elixir, ana_elixir_on, card_ids, gap};
use crate::support::ana::new_user;
use crate::support::llm::Scripted;
use crate::support::{app_on, get, patch, pg_app, pg_app_with, pg_repositories, post};

/// The notes of `skill`'s step.
async fn content(app: &Router, user: &str, skill: &str) -> Value {
    let reply = get(app.clone(), &format!("{user}/skills/{skill}/contents")).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.json());
    reply.json()["items"][0].clone()
}

/// The goal stack value for `q`.
async fn goal_value(app: &Router, q: &str) -> String {
    let page = get(app.clone(), &format!("/api/v1/goal-stacks?q={q}"))
        .await
        .json();
    page["items"][0]["value"].as_str().unwrap().to_owned()
}

/// Ana with the Elixir goal on an app whose model is `llm`.
async fn ana_with(pool: &PgPool, llm: Arc<Scripted>) -> (Router, String) {
    ana_elixir_on(pg_app_with(pool, llm).await).await
}

/// A reply that keeps the rules.
fn good_notes() -> Value {
    json!({
        "transfer": "Like the Django ORM. Queries are explicit here.",
        "lesson": [
            {"title": "The idea", "text": "Schemas map tables."},
            {"title": "From what you know", "text": "Models become schemas."}
        ]
    })
}

#[sqlx::test(migrations = false)]
async fn with_the_ai_on_a_step_gets_its_lesson_written_once(pool: PgPool) {
    let llm = Arc::new(Scripted::new(Ok(good_notes())));
    let (app, user) = ana_with(&pool, llm.clone()).await;
    let ids = card_ids(&gap(&app, &user).await);
    let c = content(&app, &user, &ids[0]).await;
    assert_eq!(c["transfer"]["source"], "ai");
    assert_eq!(c["transfer"]["hint"], "Like the Django ORM.");
    assert_eq!(c["notice"], Value::Null);
    assert_eq!(c["lesson"][1]["title"], "From what you know");
    let kinds: Vec<&Value> = c["explain"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| &a["kind"])
        .collect();
    assert_eq!(kinds, ["home", "example", "mistakes"]);
    assert_eq!(c["explain"][0]["label"], "Explain it through Python");
    assert_ne!(c["exercise"]["items"], json!([]));
    assert!(c["doneHint"].as_str().unwrap().contains("XP"));
    assert_eq!(content(&app, &user, &ids[0]).await, c, "cached");
    assert_eq!(llm.calls(), 1);
    post(&app, format!("{user}/paths"), json!({})).await;
    assert_eq!(mark_done(&app, &user, &ids[0]).await, StatusCode::CREATED);
    assert_eq!(
        content(&app, &user, &ids[1]).await["transfer"]["source"],
        "ai"
    );
    let off = json!({"value": false});
    patch(&app, format!("{user}/settings/ai-assistance"), off).await;
    let c = content(&app, &user, &ids[0]).await;
    assert!(
        c["notice"]
            .as_str()
            .unwrap()
            .starts_with("AI assistance is off")
    );
    assert_eq!(
        (c["lesson"].clone(), c["explain"].clone()),
        (Value::Null, json!([]))
    );
    assert_eq!(llm.calls(), 2, "off never asks the model");
    let none = uuid::Uuid::now_v7();
    let reply = get(app.clone(), &format!("{user}/skills/{none}/contents")).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = false)]
async fn a_failing_or_rule_breaking_ai_leaves_the_labelled_template(pool: PgPool) {
    let down = Arc::new(Scripted::new(Err(LlmError::Unavailable("503".into()))));
    let broken = json!({"transfer": "", "lesson": []});
    let replies = [
        down,
        Arc::new(Scripted::new(Ok(broken))),
        Arc::new(Scripted::new(Ok(json!([1])))),
    ];
    for llm in replies {
        let (app, user) = ana_with(&pool, llm.clone()).await;
        let first = card_ids(&gap(&app, &user).await)[0].clone();
        for _ in 0..2 {
            let c = content(&app, &user, &first).await;
            assert_eq!(c["transfer"]["source"], "template");
            assert!(
                c["notice"]
                    .as_str()
                    .unwrap()
                    .starts_with("AI coach unavailable")
            );
            assert_eq!(
                (c["lesson"].clone(), c["explain"].clone()),
                (Value::Null, json!([]))
            );
        }
        assert_eq!(
            llm.calls(),
            2,
            "nothing is cached, so the next view asks again"
        );
    }
}

#[sqlx::test(migrations = false)]
async fn everyone_with_the_same_home_stack_shares_the_notes(pool: PgPool) {
    let llm = Arc::new(Scripted::new(Ok(good_notes())));
    let app = pg_app_with(&pool, llm.clone()).await;
    let (_, ana) = ana_elixir_on(app.clone()).await;
    let (_, twin) = ana_elixir_on(app.clone()).await;
    let first = card_ids(&gap(&app, &ana).await)[0].clone();
    let mine = content(&app, &ana, &first).await;
    assert_eq!(content(&app, &twin, &first).await["lesson"], mine["lesson"]);
    assert_eq!(llm.calls(), 1);
}

/// A cache that always fails.
#[derive(Debug)]
struct BrokenCache;

#[async_trait::async_trait]
impl SkillContentRepository for BrokenCache {
    async fn get(&self, _key: &ContentKey) -> Result<Option<AiNotes>, RepoError> {
        Err(RepoError::Corrupt("test".into()))
    }

    async fn put(&self, _key: &ContentKey, _notes: &AiNotes) -> Result<(), RepoError> {
        Err(RepoError::Corrupt("test".into()))
    }
}

#[sqlx::test(migrations = false)]
async fn a_broken_cache_never_breaks_the_notes(pool: PgPool) {
    let llm = Arc::new(Scripted::new(Ok(good_notes())));
    let mut repositories = pg_repositories(&pool, llm.clone()).await;
    repositories.skill_contents = Arc::new(BrokenCache);
    let (app, user) = ana_elixir_on(app_on(repositories)).await;
    let first = card_ids(&gap(&app, &user).await)[0].clone();
    for _ in 0..2 {
        assert_eq!(
            content(&app, &user, &first).await["transfer"]["source"],
            "ai"
        );
    }
    assert_eq!(llm.calls(), 2, "nothing was cached");
}

#[sqlx::test(migrations = false)]
async fn a_new_language_and_framework_compare_with_what_the_user_knows(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let express = goal_value(&app, "express").await;
    post(
        &app,
        format!("{user}/goals"),
        json!({"type": "stack", "stackId": express}),
    )
    .await;
    let path = post(&app, format!("{user}/paths"), json!({})).await.json();
    let mut titles = Vec::new();
    for item in path["timeline"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["isStep"] == true)
    {
        let c = content(&app, &user, item["id"].as_str().unwrap()).await;
        let code = &c["transfer"]["code"];
        titles.push((
            c["transfer"]["title"].clone(),
            code["from"]["label"].clone(),
        ));
    }
    let has = |t: &str, from: &str| titles.iter().any(|(a, b)| a == t && b == from);
    assert!(has("New for you", "Python · what you know"), "{titles:?}");
    assert!(
        has("Coming from Django", "Django · what you know"),
        "{titles:?}"
    );
    let capstone = titles
        .iter()
        .find(|(t, _)| t == "Putting it together")
        .unwrap();
    assert_eq!(capstone.1, Value::Null, "the capstone has no comparison");
}

#[sqlx::test(migrations = false)]
async fn without_a_home_stack_a_language_step_has_no_comparison(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = new_user(&app, "Mia").await;
    post(
        &app,
        format!("{user}/goals"),
        json!({"type": "stack", "stackId": "rust-lang"}),
    )
    .await;
    let first = card_ids(&gap(&app, &user).await)[0].clone();
    let c = content(&app, &user, &first).await;
    assert_eq!(c["transfer"]["title"], "New for you");
    assert_eq!(c["transfer"]["source"], "ai", "the fake model wrote it");
    assert_eq!(
        c["explain"][0]["kind"], "example",
        "no home language to explain through"
    );
}
