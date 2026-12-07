//! Every AI spot with the failing provider, as `LLM_PROVIDER=failing` builds it: each one shows
//! its labelled fallback and the core keeps working.

#[allow(dead_code, unused_imports)]
mod support;

use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use backend::llm::{FailingProvider, Limits, ResilientLlm};
use serde_json::{Value, json};
use sqlx::PgPool;

use support::ana::ana_draft;
use support::in_memory::Store;
use support::{app_with, get, pg_repositories, post, put};

/// Ana with the Elixir goal and a built path, on an app whose model always fails; returns the
/// app, her URL and the path's step ids.
async fn ana(pool: &PgPool) -> (Router, String, Vec<String>) {
    let llm = Arc::new(ResilientLlm::new(FailingProvider, Limits::default()));
    let app = app_with(
        pg_repositories(pool, llm).await,
        &[("LLM_PROVIDER", "failing")],
    );
    let user = post(&app, "/api/v1/users", ana_draft(&Store::seeded()))
        .await
        .json();
    let url = format!("/api/v1/users/{}", user["userId"].as_str().unwrap());
    let goal = json!({"type": "stack", "stackId": "elixir"});
    post(&app, format!("{url}/goals"), goal).await;
    let path = post(&app, format!("{url}/paths"), json!({})).await.json();
    let steps = (path["timeline"].as_array().unwrap().iter())
        .filter(|i| i["isStep"] == true)
        .map(|i| i["id"].as_str().unwrap().to_owned())
        .collect();
    (app, url, steps)
}

#[sqlx::test(migrations = false)]
async fn step_notes_fall_back_to_the_labelled_template(pool: PgPool) {
    let (app, user, steps) = ana(&pool).await;
    for step in &steps {
        let reply = get(app.clone(), &format!("{user}/skills/{step}/contents")).await;
        assert_eq!(reply.status, StatusCode::OK);
        let c = &reply.json()["items"][0];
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
        assert_ne!(
            c["exercise"]["items"],
            json!([]),
            "the exercise is unchanged"
        );
    }
}

#[sqlx::test(migrations = false)]
async fn the_level_quiz_answers_503_and_the_dialog_offers_picking(pool: PgPool) {
    let (app, user, steps) = ana(&pool).await;
    let reply = get(app.clone(), &format!("{user}/skills/{}/quizzes", steps[0])).await;
    assert_eq!(reply.status, StatusCode::SERVICE_UNAVAILABLE);
    let reason = reply.json()["error"].as_str().unwrap().to_owned();
    assert!(reason.starts_with("The AI quiz is unavailable"), "{reason}");
    // After a step is done, the level dialog opens on picking the level, saying why.
    let items = get(
        app.clone(),
        &format!("{user}/skills/{}/checklist-items", steps[0]),
    )
    .await;
    for item in 0..items.json()["checked"].as_array().unwrap().len() {
        let url = format!("{user}/skills/{}/checklist-items/{item}", steps[0]);
        put(&app, url, json!({"isDone": true})).await;
    }
    let done = post(
        &app,
        format!("{user}/skills/{}/completions", steps[0]),
        json!({}),
    )
    .await;
    assert_eq!(done.status, StatusCode::CREATED);
    let paths = get(app.clone(), &format!("{user}/paths")).await.json();
    let path = paths["items"].as_array().unwrap().last().unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let report = get(
        app.clone(),
        &format!("{user}/paths/{path}/progress-reports"),
    )
    .await
    .json();
    let quiz = &report["items"][0]["levelCheck"]["quiz"];
    assert_eq!(quiz["available"], false);
    assert!(
        quiz["text"]
            .as_str()
            .unwrap()
            .starts_with("The AI quiz is unavailable")
    );
}

#[sqlx::test(migrations = false)]
async fn explain_more_answers_503_with_a_plain_reason(pool: PgPool) {
    let (app, user, steps) = ana(&pool).await;
    let url = format!("{user}/skills/{}/explanations", steps[0]);
    let reply = post(&app, url, json!({"kind": "example"})).await;
    assert_eq!(reply.status, StatusCode::SERVICE_UNAVAILABLE);
    let reason = reply.json()["error"].as_str().unwrap().to_owned();
    assert!(reason.starts_with("The AI could not answer"), "{reason}");
}

#[sqlx::test(migrations = false)]
async fn a_custom_skill_draft_falls_back_to_the_labelled_template(pool: PgPool) {
    let (app, user, _) = ana(&pool).await;
    let reply = post(
        &app,
        format!("{user}/custom-skill-drafts"),
        json!({"name": "Oban"}),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    let draft = reply.json();
    assert_eq!(draft["source"], "fallback");
    assert!(
        draft["notice"]
            .as_str()
            .unwrap()
            .starts_with("AI coach unavailable")
    );
}

#[sqlx::test(migrations = false)]
async fn stack_suggestions_fall_back_to_the_labelled_keyword_match(pool: PgPool) {
    let (app, _, _) = ana(&pool).await;
    let body = json!({"description": "A Phoenix LiveView app", "homeStack": "Python / Django"});
    let reply = post(&app, "/api/v1/stack-suggestions", body).await;
    assert_eq!(reply.status, StatusCode::OK);
    let s = reply.json();
    assert_eq!(
        (&s["source"], &s["stacks"][0]["stackId"]),
        (&json!("fallback"), &json!("elixir"))
    );
    assert!(
        s["notice"]
            .as_str()
            .unwrap()
            .starts_with("Matched without the AI")
    );
}

#[sqlx::test(migrations = false)]
async fn project_skills_fall_back_to_the_labelled_words(pool: PgPool) {
    let (app, url, _) = ana(&pool).await;
    let goal = json!({"type": "project", "description": "A live chat", "stackId": "elixir"});
    post(&app, format!("{url}/goals"), goal).await;
    let view = get(app, &format!("{url}/gap-items")).await.json();
    let first = &view["review"]["items"][0];
    assert_eq!(
        (&first["name"], &first["source"]),
        (&json!("Redis"), &json!("fallback"))
    );
}

#[sqlx::test(migrations = false)]
async fn the_path_says_its_notes_are_the_template(pool: PgPool) {
    let (app, url, _) = ana(&pool).await;
    let paths = get(app.clone(), &format!("{url}/paths")).await.json();
    let id = paths["items"][0]["id"].as_str().unwrap();
    let path = get(app, &format!("{url}/paths/{id}")).await.json();
    assert_eq!(path["notesSource"], "template");
}
