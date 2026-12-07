//! Route 52, `…/skills/{skill_id}/explanations`: the AI's answer to one fixed action, written
//! once per step and kind; 503 with a plain reason when the AI is off or fails.

use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use backend::domain::skill_content::ExplainKind;
use backend::domain::skill_explanation::AiAnswer;
use backend::ports::{ContentKey, LlmError, RepoError, SkillExplanationRepository};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::api::skill_quiz::ana_path;
use crate::api::user_gap_item::{ana_elixir, ana_elixir_on};
use crate::support::ana::new_user;
use crate::support::llm::Scripted;
use crate::support::{app_on, patch, pg_app, pg_app_with, pg_repositories, post};

/// `POST …/explanations {kind}` on `skill`'s step.
async fn explain(app: &Router, user: &str, skill: &str, kind: &str) -> (StatusCode, Value) {
    let url = format!("{user}/skills/{skill}/explanations");
    let reply = post(app, url, json!({ "kind": kind })).await;
    (reply.status, reply.json())
}

/// Ana's path on an app whose model is `llm`.
async fn ana_with(pool: &PgPool, llm: Arc<Scripted>) -> (Router, String, Vec<String>) {
    let (app, user) = ana_elixir_on(pg_app_with(pool, llm).await).await;
    ana_path(app, user).await
}

#[sqlx::test(migrations = false)]
async fn each_action_gets_the_ai_answer_titled_like_its_button(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let (app, user, steps) = ana_path(app, user).await;
    let (status, home) = explain(&app, &user, &steps[0], "home").await;
    assert_eq!(status, StatusCode::CREATED, "{home}");
    assert_eq!(home["title"], "Explain it through Python");
    assert_eq!(
        (home["kind"].clone(), home["source"].clone()),
        (json!("home"), json!("ai"))
    );
    let capstone = explain(&app, &user, steps.last().unwrap(), "mistakes").await;
    assert_eq!(capstone.0, StatusCode::CREATED);
    assert_eq!(capstone.1["title"], "Common mistakes");
    let free = explain(&app, &user, &steps[0], "write me a poem").await;
    assert_eq!(free.0, StatusCode::UNPROCESSABLE_ENTITY, "never free text");
    assert_eq!(free.1["fields"]["kind"], "Pick one of the explain actions.");
    let none = uuid::Uuid::now_v7().to_string();
    assert_eq!(
        explain(&app, &user, &none, "example").await.0,
        StatusCode::NOT_FOUND
    );
    patch(
        &app,
        format!("{user}/settings/ai-assistance"),
        json!({"value": false}),
    )
    .await;
    let (status, off) = explain(&app, &user, &steps[0], "example").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(
        off["error"]
            .as_str()
            .unwrap()
            .starts_with("AI assistance is off")
    );
}

#[sqlx::test(migrations = false)]
async fn without_a_home_stack_there_is_nothing_to_explain_through(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = new_user(&app, "Mia").await;
    let goal = json!({"type": "stack", "stackId": "rust-lang"});
    post(&app, format!("{user}/goals"), goal).await;
    let (app, user, steps) = ana_path(app, user).await;
    assert_eq!(
        explain(&app, &user, &steps[0], "home").await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        explain(&app, &user, &steps[0], "example").await.0,
        StatusCode::CREATED
    );
}

#[sqlx::test(migrations = false)]
async fn an_answer_is_written_once_and_a_failure_is_never_kept(pool: PgPool) {
    let good = Arc::new(Scripted::new(Ok(json!({"text": "Like a Django view."}))));
    let (app, user, steps) = ana_with(&pool, good.clone()).await;
    for _ in 0..2 {
        assert_eq!(
            explain(&app, &user, &steps[0], "example").await.1["text"],
            "Like a Django view."
        );
    }
    assert_eq!(good.calls(), 1);
    let replies = [
        Err(LlmError::Unavailable("503".into())),
        Ok(json!({"text": " "})),
        Ok(json!([1])),
    ];
    for reply in replies {
        let llm = Arc::new(Scripted::new(reply));
        let (app, user, steps) = ana_with(&pool, llm.clone()).await;
        for _ in 0..2 {
            let (status, body) = explain(&app, &user, &steps[0], "mistakes").await;
            assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
            assert!(
                body["error"]
                    .as_str()
                    .unwrap()
                    .starts_with("The AI could not answer")
            );
        }
        assert_eq!(llm.calls(), 2);
    }
}

/// A cache that always fails.
#[derive(Debug)]
struct BrokenCache;

#[async_trait::async_trait]
impl SkillExplanationRepository for BrokenCache {
    async fn get(&self, _: &ContentKey, _: ExplainKind) -> Result<Option<AiAnswer>, RepoError> {
        Err(RepoError::Corrupt("test".into()))
    }

    async fn put(&self, _: &ContentKey, _: ExplainKind, _: &AiAnswer) -> Result<(), RepoError> {
        Err(RepoError::Corrupt("test".into()))
    }
}

#[sqlx::test(migrations = false)]
async fn a_broken_cache_never_breaks_the_answer(pool: PgPool) {
    let llm = Arc::new(Scripted::new(Ok(json!({"text": "An answer."}))));
    let mut repositories = pg_repositories(&pool, llm.clone()).await;
    repositories.skill_explanations = Arc::new(BrokenCache);
    let (app, user) = ana_elixir_on(app_on(repositories)).await;
    let (app, user, steps) = ana_path(app, user).await;
    for _ in 0..2 {
        assert_eq!(
            explain(&app, &user, &steps[0], "home").await.0,
            StatusCode::CREATED
        );
    }
    assert_eq!(llm.calls(), 2, "nothing was cached");
}
