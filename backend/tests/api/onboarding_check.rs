//! Route 10, `POST /api/v1/onboarding-checks`: the wizard's draft checked step by step, with
//! quick-add and the goal stacks for its home stack. Nothing is saved.

use axum::Router;
use axum::http::StatusCode;
use serde_json::{Value, json};

use crate::support::ana::ana_draft;
use crate::support::in_memory::Store;
use crate::support::{get, memory_app, post};

const CHECKS: &str = "/api/v1/onboarding-checks";
const ALL: [&str; 4] = ["name", "home", "skills", "goal"];

/// The check of `draft`, which must answer 200.
async fn check(app: &Router, draft: Value) -> Value {
    let reply = post(app, CHECKS, draft).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.json());
    reply.json()
}

/// Ana's draft with `goal`, every step confirmed.
fn ana_with(store: &Store, goal: Value) -> Value {
    let mut draft = ana_draft(store);
    draft["goal"] = goal;
    draft["confirmed"] = json!(ALL);
    draft
}

#[tokio::test]
async fn anas_confirmed_draft_is_ready_for_her_gap() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let c = check(
        &app,
        ana_with(&store, json!({"type": "stack", "stackId": "elixir"})),
    )
    .await;
    assert_eq!(
        (&c["doneCount"], &c["percent"], &c["canAnalyze"]),
        (&json!(4), &json!(100), &json!(true))
    );
    let ready = c["readyText"].as_str().unwrap();
    assert!(
        ready.starts_with("Ready. Ana, Python / Django to Elixir"),
        "{ready}"
    );
    assert_eq!(
        c["steps"][0],
        json!({"id": "name", "done": true, "summary": "Ana"})
    );
    assert_eq!(c["steps"][2]["summary"], "Python 4 (6 y) · Django 4 (5 y)");
    assert!(
        c["steps"][3]["summary"]
            .as_str()
            .unwrap()
            .starts_with("New stack · Elixir")
    );
    assert_eq!(
        (&c["goalType"], &c["addedText"], &c["errors"]),
        (&json!("stack"), &json!("2 added"), &json!({}))
    );
    let quick: Vec<&str> = c["quickAdd"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert!(!quick.is_empty() && !quick.contains(&"Django"), "{quick:?}");
    let stacks = c["goalStacks"].as_array().unwrap();
    assert!(
        stacks.iter().all(|s| s["label"] != "Python"),
        "not her own language"
    );
}

#[tokio::test]
async fn a_newcomer_needs_a_name_and_a_goal() {
    let app = memory_app(&Store::seeded());
    let draft = json!({"name": "Sam", "confirmed": ["name", "home", "skills"]});
    let c = check(&app, draft).await;
    assert_eq!(
        (&c["doneCount"], &c["percent"], &c["canAnalyze"]),
        (&json!(3), &json!(75), &json!(false))
    );
    assert_eq!(c["errors"], json!({"goal": "Pick a goal."}));
    assert_eq!(
        c["steps"][1]["summary"],
        "No home stack yet · starting fresh"
    );
    assert_eq!(
        c["steps"][2]["summary"],
        "No skills yet · add them later on Profile"
    );
    assert_eq!(
        (&c["readyText"], &c["goalType"]),
        (&json!("Finish all steps to see your gap."), &Value::Null)
    );
    assert_ne!(c["goalStacks"], json!([]));
    let unconfirmed = check(&app, json!({"name": "Sam"})).await;
    assert_eq!(
        unconfirmed["doneCount"], 0,
        "valid steps still wait for Continue"
    );
}

#[tokio::test]
async fn the_home_stack_needs_years_and_a_level_for_each_of_its_skills() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let mut draft = ana_with(&store, json!({"type": "stack", "stackId": "elixir"}));
    draft["skills"] = json!([draft["skills"][0]]);
    let c = check(&app, draft.clone()).await;
    assert_eq!(
        c["errors"]["homeStack"],
        "Enter your years and level for Django."
    );
    assert_eq!(
        (&c["steps"][1]["done"], &c["steps"][2]["done"]),
        (&json!(false), &json!(true))
    );
    draft["skills"][0]["level"] = json!(0);
    let c = check(&app, draft.clone()).await;
    assert_eq!(
        c["errors"]["homeStack"],
        "Enter your years and level for Python and Django."
    );
    assert_eq!(
        c["steps"][2]["done"], false,
        "a skill with an invalid level"
    );
    draft["homeStack"] = json!("Cobol / Mainframe");
    let c = check(&app, draft).await;
    assert_eq!(
        c["errors"]["homeStack"],
        "Pick your home stack from the list."
    );
    assert_eq!(c["steps"][1]["summary"], "Cobol / Mainframe");
}

#[tokio::test]
async fn skills_come_from_the_graph() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let mut draft = ana_with(&store, json!({"type": "stack", "stackId": "elixir"}));
    let unknown = json!({"skillId": uuid::Uuid::now_v7(), "level": 2, "years": 1});
    draft["skills"].as_array_mut().unwrap().push(unknown);
    let c = check(&app, draft).await;
    assert_eq!(c["errors"]["skills"], "Pick skills from the list.");
    assert_eq!(
        (&c["steps"][2]["done"], &c["addedText"]),
        (&json!(false), &json!("2 added"))
    );
}

#[tokio::test]
async fn every_kind_of_goal_is_checked() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let role = json!({"type": "role", "roleId": "Backend Engineer", "stackId": "rust"});
    let c = check(&app, ana_with(&store, role)).await;
    assert_eq!(
        (&c["goalType"], &c["steps"][3]["summary"]),
        (
            &json!("role"),
            &json!("Role · Backend Engineer · Rust / Axum")
        )
    );
    assert!(
        c["readyText"]
            .as_str()
            .unwrap()
            .ends_with("to Role · Backend Engineer · Rust / Axum.")
    );
    let stranger = json!({"type": "role", "roleId": "Wizard", "stackId": "rust"});
    let c = check(&app, ana_with(&store, stranger)).await;
    assert_eq!(
        (&c["errors"]["goal"], &c["steps"][3]["done"]),
        (&json!("Pick a role from the list."), &json!(false))
    );
    let project = json!({"type": "project", "description": "  A chat app  "});
    let c = check(&app, ana_with(&store, project)).await;
    assert_eq!(
        (&c["goalType"], &c["steps"][3]["summary"]),
        (&json!("project"), &json!("Project · A chat app"))
    );
    let empty = json!({"type": "project", "description": " "});
    let c = check(&app, ana_with(&store, empty)).await;
    assert!(c["errors"]["goal"].is_string(), "the goal step shows it");
    assert_eq!(c["errors"]["description"], Value::Null);
    let unknown = json!({"type": "stack", "stackId": "cobol"});
    let c = check(&app, ana_with(&store, unknown)).await;
    assert_eq!(c["errors"]["goal"], "Pick a stack from the list.");
}

#[tokio::test]
async fn a_stack_goal_comes_from_the_list_for_the_home_stack() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let every = get(app.clone(), "/api/v1/goal-stacks?q=Python&limit=50")
        .await
        .json();
    let python = every["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["label"] == "Python")
        .unwrap()["value"]
        .clone();
    let c = check(
        &app,
        ana_with(&store, json!({"type": "stack", "stackId": python})),
    )
    .await;
    assert_eq!(
        c["errors"]["goal"],
        "Pick a stack from the list for your home stack."
    );
    assert_eq!(c["steps"][3]["done"], false);
}

#[tokio::test]
async fn an_unknown_step_is_refused() {
    let app = memory_app(&Store::seeded());
    let reply = post(&app, CHECKS, json!({"name": "Sam", "confirmed": ["cv"]})).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.json()["fields"]["confirmed"], "Unknown wizard step.");
}

#[tokio::test]
async fn edge_cases_keep_their_step_open() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let goal = json!({"type": "stack", "stackId": "elixir"});
    for name in [" ", &"x".repeat(81)] {
        let mut draft = ana_with(&store, goal.clone());
        draft["name"] = json!(name);
        let c = check(&app, draft).await;
        assert_eq!(c["steps"][0]["done"], false, "{name:?}");
    }
    let mut draft = ana_with(&store, goal.clone());
    (draft["homeStack"], draft["skills"]) = (json!("   "), json!([]));
    let c = check(&app, draft).await;
    assert_eq!(
        (&c["steps"][1]["done"], &c["errors"]),
        (&json!(true), &json!({}))
    );
    let mut draft = ana_with(&store, goal.clone());
    let docker = store.lock().skill_named("Docker").0;
    let old = json!({"skillId": docker, "level": 3, "years": 61});
    draft["skills"]
        .as_array_mut()
        .unwrap()
        .extend([old.clone(), old]);
    draft["confirmed"] = json!(["skills", "skills"]);
    let c = check(&app, draft).await;
    assert_eq!(c["errors"]["skills"], "Each skill can be added once.");
    assert!(c["errors"][format!("years:{docker}")].is_string());
    assert_eq!(
        (&c["doneCount"], &c["steps"][1]["done"]),
        (&json!(0), &json!(false))
    );
    let role = json!({"type": "role", "roleId": "Backend Engineer"});
    let c = check(&app, ana_with(&store, role)).await;
    assert_eq!(c["errors"]["goal"], "Pick a stack from the list.");
}

#[tokio::test]
async fn years_still_being_typed_are_a_field_message_not_a_broken_request() {
    let store = Store::seeded();
    let app = memory_app(&store);
    for years in [json!(null), json!(-1), json!(1.5), json!(300)] {
        let mut draft = ana_draft(&store);
        draft["skills"][0]["years"] = years.clone();
        let key = format!("years:{}", draft["skills"][0]["skillId"].as_str().unwrap());
        let c = check(&app, draft.clone()).await;
        assert_eq!(c["errors"][&key], "Use 0 to 60 years.", "{years}");
        let saved = post(&app, "/api/v1/users", draft).await;
        assert_eq!(saved.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    let user = post(&app, "/api/v1/users", ana_draft(&store)).await.json();
    let user = format!("/api/v1/users/{}", user["userId"].as_str().unwrap());
    let python = ana_draft(&store)["skills"][0]["skillId"].clone();
    let skill = format!("{user}/skills/{}", python.as_str().unwrap());
    let level = |years: Value| json!({"level": 4, "years": years});
    let kept = crate::support::patch(&app, &skill, level(json!(null))).await;
    assert_eq!(kept.status, StatusCode::OK, "blank keeps the years");
    let wrong = crate::support::patch(&app, &skill, level(json!(300))).await;
    assert_eq!(wrong.json()["fields"]["years"], "Use 0 to 60 years.");
}

#[tokio::test]
async fn the_wizards_search_offers_no_custom_skill() {
    let app = memory_app(&Store::seeded());
    let found = async |query: &str| {
        let url = format!("/api/v1/skills?q=zzz{query}");
        get(app.clone(), &url).await.json()["items"]
            .as_array()
            .unwrap()
            .len()
    };
    assert_eq!((found("").await, found("&custom=false").await), (1, 0));
}
