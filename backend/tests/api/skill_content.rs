//! Route 51, `…/skills/{skill_id}/contents`: a step's notes, the template until the AI writes
//! them, with a code comparison from what the user knows.

use axum::Router;
use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::api::skill_checklist_item::mark_done;
use crate::api::user_gap_item::{ana_elixir, card_ids, gap};
use crate::support::ana::new_user;
use crate::support::{get, patch, pg_app, post};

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

#[sqlx::test(migrations = false)]
async fn every_step_has_its_template_until_the_ai_writes_it(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let ids = card_ids(&gap(&app, &user).await);
    let c = content(&app, &user, &ids[0]).await;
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
    assert_ne!(c["exercise"]["items"], json!([]));
    assert!(c["doneHint"].as_str().unwrap().contains("XP"));
    post(&app, format!("{user}/paths"), json!({})).await;
    assert_eq!(mark_done(&app, &user, &ids[0]).await, StatusCode::CREATED);
    let next = content(&app, &user, &ids[1]).await;
    assert_eq!(
        next["transfer"]["source"], "template",
        "after a finished step too"
    );
    let off = json!({"value": false});
    patch(&app, format!("{user}/settings/ai-assistance"), off).await;
    let c = content(&app, &user, ids.last().unwrap()).await;
    assert!(
        c["notice"]
            .as_str()
            .unwrap()
            .starts_with("AI assistance is off")
    );
    let none = uuid::Uuid::now_v7();
    let reply = get(app.clone(), &format!("{user}/skills/{none}/contents")).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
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
}

#[test]
fn notes_the_ai_wrote_say_so() {
    use backend::api::dto::skill_content::{ContentSource, SkillContent};
    use backend::domain::SkillId;
    use backend::domain::skill_content::{self as content, StepContent, Transfer};
    use backend::domain::stack_plan::Exercise;
    let notes = StepContent {
        skill_id: SkillId(uuid::Uuid::nil()),
        why: String::new(),
        notice: None,
        transfer: Transfer {
            title: String::new(),
            source: content::ContentSource::Ai,
            text: String::new(),
            hint: String::new(),
            code: None,
        },
        exercise: Exercise {
            prompt: String::new(),
            items: Vec::new(),
        },
        resources: Vec::new(),
        done_hint: String::new(),
    };
    assert_eq!(SkillContent::from(notes).transfer.source, ContentSource::Ai);
}
