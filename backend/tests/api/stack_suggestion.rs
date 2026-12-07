//! Route 8, `POST /api/v1/stack-suggestions`: up to three goal stacks for a project, from the
//! AI or, labelled, from the description's words matched in the skill graph.

use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use backend::ports::LlmError;
use backend::services::StackSuggestionService;
use serde_json::{Value, json};

use crate::support::ana::new_user;
use crate::support::in_memory::{InMemoryUserSettingRepository, Store};
use crate::support::llm::Scripted;
use crate::support::{catalog, memory_app, patch, post, static_dir, test_state};

mod keywords;

const URL: &str = "/api/v1/stack-suggestions";

/// The app with a model that always answers `reply`.
pub(crate) fn app_answering(reply: Result<Value, LlmError>) -> Router {
    let store = Store::seeded();
    let mut state = test_state(&[], &store);
    let llm = Arc::new(Scripted::new(reply));
    let settings = state_settings(&store);
    state.stack_suggestion = Arc::new(StackSuggestionService::new(catalog(), llm, settings));
    backend::app(state, &static_dir(), None)
}

/// The in-memory settings over `store`.
fn state_settings(store: &Store) -> Arc<InMemoryUserSettingRepository> {
    Arc::new(InMemoryUserSettingRepository(store.clone()))
}

/// The suggestions for `body`, which must answer 200.
pub(crate) async fn suggest(app: &Router, body: Value) -> Value {
    let reply = post(app, URL, body).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.json());
    reply.json()
}

/// The suggested stacks' keys.
pub(crate) fn keys(s: &Value) -> Vec<&str> {
    let stacks = s["stacks"].as_array().unwrap();
    stacks
        .iter()
        .map(|x| x["stackId"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn the_ai_picks_stacks_from_the_goal_list() {
    let app = memory_app(&Store::seeded());
    let body = json!({"description": "A live chat app", "homeStack": "Python / Django"});
    let s = suggest(&app, body).await;
    assert_eq!((&s["source"], &s["notice"]), (&json!("ai"), &Value::Null));
    assert_eq!(keys(&s)[0], "elixir");
    assert_eq!(s["stacks"][0]["label"], "Elixir / Phoenix");
    assert_eq!(s["stacks"][0]["distance"], "far");
    assert_eq!(
        (&s["stacks"][0]["best"], &s["stacks"][1]["best"]),
        (&json!(true), &json!(false))
    );
    let others = s["others"].as_array().unwrap();
    assert!(others.iter().all(|o| o["stackId"] != "elixir"));
    assert!(
        others.iter().all(|o| o["label"] != "Python / Django"),
        "never the home stack"
    );
    let none = suggest(&app, json!({"description": "A live chat app"})).await;
    assert_eq!(none["stacks"][0]["distance"], Value::Null, "no home stack");
}

#[tokio::test]
async fn without_the_ai_the_words_are_matched_and_labelled() {
    for reply in [
        Err(LlmError::Timeout),
        Ok(json!({"stacks": [{"stackId": "cobol", "reason": "Old."}]})),
        Ok(json!({"stacks": [{"stackId": "elixir", "reason": " "}]})),
        Ok(json!({"nope": true})),
    ] {
        let app = app_answering(reply);
        let body = json!({"description": "Realtime dashboards with Phoenix LiveView", "homeStack": "Python / Django"});
        let s = suggest(&app, body).await;
        assert_eq!(s["source"], "fallback");
        assert!(
            s["notice"]
                .as_str()
                .unwrap()
                .starts_with("Matched without the AI")
        );
        assert_eq!(keys(&s)[0], "elixir");
        assert_eq!(s["stacks"][0]["reason"], "Matches “Phoenix” (its name).");
    }
}

#[tokio::test]
async fn the_ais_picks_are_checked() {
    let reply = json!({"stacks": [
        {"stackId": "cobol", "reason": "Invented."},
        {"stackId": "Elixir / Phoenix", "reason": "By name."},
        {"stackId": "elixir", "reason": "Twice."},
        {"stackId": "go", "reason": "One."},
        {"stackId": "rust", "reason": "Two."},
        {"stackId": "kotlin", "reason": "Too many."}
    ]});
    let s = suggest(&app_answering(Ok(reply)), json!({"description": "x"})).await;
    assert_eq!(s["source"], "ai");
    assert_eq!(keys(&s).len(), 3);
    assert_eq!(s["stacks"][0]["reason"], "By name.");
}

#[tokio::test]
async fn bad_input_is_422() {
    let app = memory_app(&Store::seeded());
    let blank = post(&app, URL, json!({"description": " "})).await;
    assert_eq!(blank.status, StatusCode::UNPROCESSABLE_ENTITY);
    let long = post(&app, URL, json!({"description": "x".repeat(2_001)})).await;
    assert_eq!(
        long.json()["fields"]["description"],
        "Use at most 2000 characters."
    );
    let home = json!({"description": "x", "homeStack": "x".repeat(81)});
    assert_eq!(
        post(&app, URL, home).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[tokio::test]
async fn an_existing_users_ai_switch_is_honoured() {
    let app = memory_app(&Store::seeded());
    let user = new_user(&app, "Mia").await;
    let id = user.rsplit('/').next().unwrap();
    let body = json!({"description": "A Phoenix app", "userId": id});
    assert_eq!(suggest(&app, body.clone()).await["source"], "ai");
    let off = json!({"value": false});
    patch(&app, format!("{user}/settings/ai-assistance"), off).await;
    let s = suggest(&app, body).await;
    assert_eq!(
        (&s["source"], &s["stacks"][0]["stackId"]),
        (&json!("fallback"), &json!("elixir"))
    );
    let bad = post(&app, URL, json!({"description": "x", "userId": "nope"})).await;
    assert_eq!(bad.json()["fields"]["userId"], "Not a valid user id.");
    let gone = json!({"description": "x", "userId": uuid::Uuid::now_v7(), "homeStack": ""});
    assert_eq!(post(&app, URL, gone).await.status, StatusCode::NOT_FOUND);
}
