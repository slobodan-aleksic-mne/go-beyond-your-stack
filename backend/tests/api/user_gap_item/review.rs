//! A project goal's suggestions: made when the goal is saved, reviewed on the gap (route 42),
//! and only the approved ones joining the gap and the path.

use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use backend::ports::LlmError;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{ana_elixir, ana_elixir_on, card_names, gap, skill_id};
use crate::support::ana::ana_draft;
use crate::support::http::Reply;
use crate::support::in_memory::Store;
use crate::support::llm::Scripted;
use crate::support::{delete, get, patch, pg_app, pg_app_with, post};

/// Makes a project on Elixir described by `description` the user's goal.
async fn project(app: &Router, user: &str, description: &str) {
    let goal = json!({"type": "project", "description": description, "stackId": "elixir"});
    let reply = post(app, format!("{user}/goals"), goal).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.json());
}

/// The suggestions as (name, status), in order.
async fn reviewed(app: &Router, user: &str) -> Vec<(String, String)> {
    let view = gap(app, user).await;
    let text = |v: &Value| v.as_str().unwrap().to_owned();
    (view["review"]["items"].as_array().unwrap().iter())
        .map(|i| (text(&i["name"]), text(&i["status"])))
        .collect()
}

/// The names of the suggestions.
async fn suggested(app: &Router, user: &str) -> Vec<String> {
    let items = reviewed(app, user).await;
    items.into_iter().map(|(name, _)| name).collect()
}

/// Sends the review decision `status` on `skill`.
async fn review(app: &Router, user: &str, skill: &str, status: &str) -> Reply {
    let url = format!("{user}/gap-items/{skill}");
    patch(app, url, json!({ "status": status })).await
}

#[sqlx::test(migrations = false)]
async fn only_approved_suggestions_join_the_gap_and_keep_their_reason(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    assert_eq!(
        gap(&app, &user).await["review"],
        Value::Null,
        "a stack goal"
    );
    project(&app, &user, "A live chat").await;
    let view = gap(&app, &user).await;
    assert_eq!(view["review"]["counts"], "2 to review · 0 approved");
    assert_eq!(view["review"]["notice"], Value::Null);
    assert_eq!(view["review"]["items"][0]["source"], "ai");
    assert_eq!(suggested(&app, &user).await, ["Redis", "JWT"]);
    assert!(!card_names(&view).contains(&"Redis".to_owned()));
    let (redis, jwt) = (skill_id(&pool, "Redis").await, skill_id(&pool, "JWT").await);
    let approved = review(&app, &user, &redis, "approved").await;
    assert_eq!(approved.json()["message"], "Redis added to your gap");
    let again = review(&app, &user, &redis, "approved").await;
    assert_eq!(again.json()["message"], "Redis is already approved");
    let rejected = review(&app, &user, &jwt, "rejected").await;
    assert_eq!(rejected.json()["message"], "JWT is rejected");
    let undone = review(&app, &user, &jwt, "suggested").await;
    assert_eq!(undone.json()["message"], "JWT is back for review");
    review(&app, &user, &jwt, "rejected").await;
    let names = card_names(&gap(&app, &user).await);
    assert!(names.contains(&"Redis".to_owned()) && !names.contains(&"JWT".to_owned()));
    let status = |name: &str, status: &str| (name.to_owned(), status.to_owned());
    assert_eq!(
        reviewed(&app, &user).await,
        [status("Redis", "approved"), status("JWT", "rejected")],
        "the order stays"
    );
    let list = gap(&app, &user).await["missing"].clone();
    assert_eq!(list["title"], "9 skills missing for your project");
    assert_eq!(list["items"][8]["origin"], "Your project");
    post(&app, format!("{user}/paths"), json!({})).await;
    let why: String = sqlx::query_scalar(
        "SELECT p.why FROM user_path_steps p JOIN skills s ON s.id = p.skill_id
         WHERE s.name = 'Redis'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(why, "It keeps what changes every second close at hand.");
}

#[sqlx::test(migrations = false)]
async fn on_a_built_path_a_decision_is_a_replan(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    project(&app, &user, "A live chat").await;
    let (redis, jwt) = (skill_id(&pool, "Redis").await, skill_id(&pool, "JWT").await);
    review(&app, &user, &redis, "approved").await;
    post(&app, format!("{user}/paths"), json!({})).await;
    // Turning down one that never joined the gap changes no path.
    let quiet = review(&app, &user, &jwt, "rejected").await;
    assert_eq!(quiet.json()["message"], "JWT is rejected");
    let undone = review(&app, &user, &redis, "suggested").await;
    let message = undone.json()["message"].clone();
    assert!(
        message.as_str().unwrap().contains("path version 2"),
        "{message}"
    );
    assert!(!card_names(&gap(&app, &user).await).contains(&"Redis".to_owned()));
    let url = format!("{user}/gap-items/{redis}");
    let stale = json!({"status": "rejected", "expectedVersion": 1});
    assert_eq!(
        patch(&app, url.clone(), stale).await.status,
        StatusCode::CONFLICT
    );
    // Approved again, then removed on the gap: shown as rejected, so it can be undone.
    review(&app, &user, &redis, "approved").await;
    delete(&app, url).await;
    assert_eq!(reviewed(&app, &user).await[0].1, "rejected");
    let sql = skill_id(&pool, "SQL").await;
    let never = review(&app, &user, &sql, "rejected").await;
    assert_eq!(
        never.json()["fields"]["status"],
        "Nothing in this gap waits for review."
    );
}

#[sqlx::test(migrations = false)]
async fn without_the_ai_each_project_gets_skills_from_its_own_words(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let off = json!({"value": false});
    patch(&app, format!("{user}/settings/ai-assistance"), off).await;
    project(&app, &user, "A live chat with photos").await;
    assert_eq!(suggested(&app, &user).await, ["Redis", "AWS S3"]);
    let view = gap(&app, &user).await;
    assert_eq!(view["review"]["items"][0]["source"], "fallback");
    let notice = view["review"]["notice"].as_str().unwrap();
    assert!(notice.starts_with("Matched without the AI"));
    project(&app, &user, "A shop with orders, payments and GraphQL").await;
    assert_eq!(
        suggested(&app, &user).await,
        ["GraphQL", "PostgreSQL", "REST API"]
    );
    project(&app, &user, "Something for my team").await;
    let view = gap(&app, &user).await;
    assert_eq!(view["review"]["items"], json!([]));
    let text = view["review"]["text"].as_str().unwrap();
    assert!(text.starts_with("Nothing in your description"));
}

#[sqlx::test(migrations = false)]
async fn a_project_that_comes_back_keeps_its_review_without_asking_again(pool: PgPool) {
    let reply = json!({"skills": [{"name": "Redis", "reason": "Fast."}]});
    let llm = Arc::new(Scripted::new(Ok(reply)));
    let (app, user) = ana_elixir_on(pg_app_with(&pool, llm.clone()).await).await;
    project(&app, &user, "A live chat").await;
    let redis = skill_id(&pool, "Redis").await;
    review(&app, &user, &redis, "rejected").await;
    let stack = json!({"type": "stack", "stackId": "rust"});
    post(&app, format!("{user}/goals"), stack).await;
    project(&app, &user, "A live chat").await;
    let kept = [("Redis".to_owned(), "rejected".to_owned())];
    assert_eq!(reviewed(&app, &user).await, kept);
    assert_eq!(llm.calls(), 1);
}

#[sqlx::test(migrations = false)]
async fn a_rule_breaking_reply_falls_back(pool: PgPool) {
    for reply in [
        Err(LlmError::Timeout),
        Ok(json!({"nope": 1})),
        Ok(json!({"skills": [{"name": "Cobol", "reason": "Old."}]})),
    ] {
        let llm = Arc::new(Scripted::new(reply));
        let (app, user) = ana_elixir_on(pg_app_with(&pool, llm).await).await;
        project(&app, &user, "A live chat").await;
        assert_eq!(
            gap(&app, &user).await["review"]["items"][0]["source"],
            "fallback"
        );
    }
}

#[sqlx::test(migrations = false)]
async fn a_new_profile_with_a_project_gets_its_suggestions(pool: PgPool) {
    let app = pg_app(&pool).await;
    let mut draft = ana_draft(&Store::seeded());
    draft["goal"] = json!({"type": "project", "description": "A live chat", "stackId": "elixir"});
    let user = post(&app, "/api/v1/users", draft).await.json();
    let user = format!("/api/v1/users/{}", user["userId"].as_str().unwrap());
    assert_eq!(suggested(&app, &user).await, ["Redis", "JWT"]);
}

#[sqlx::test(migrations = false)]
async fn parents_come_before_the_approved_skill_and_a_group_is_no_step(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let off = json!({"value": false});
    patch(&app, format!("{user}/settings/ai-assistance"), off).await;
    let stack = card_names(&gap(&app, &user).await);
    project(&app, &user, "A website and an app for phone payments").await;
    assert_eq!(
        suggested(&app, &user).await,
        ["React.js", "REST API", "React Native"]
    );
    let (react, rest) = (
        skill_id(&pool, "React.js").await,
        skill_id(&pool, "REST API").await,
    );
    let names = async || {
        let names = card_names(&gap(&app, &user).await);
        (names.into_iter().filter(|n| !stack.contains(n))).collect::<Vec<_>>()
    };
    let steps = async || -> Vec<String> {
        sqlx::query_scalar(
            "SELECT s.name FROM user_path_steps p JOIN skills s ON s.id = p.skill_id
             WHERE p.user_path_id = (SELECT id FROM user_paths ORDER BY created_at DESC LIMIT 1)
               AND s.name IN ('JavaScript', 'React.js', 'REST API', 'API') ORDER BY p.position",
        )
        .fetch_all(&pool)
        .await
        .unwrap()
    };
    review(&app, &user, &rest, "approved").await;
    post(&app, format!("{user}/paths"), json!({})).await;
    assert_eq!(steps().await, ["REST API"]);
    review(&app, &user, &react, "approved").await;
    let order = ["REST API", "JavaScript", "React.js"];
    assert_eq!(steps().await, order, "as saved");
    let path = get(app.clone(), &format!("{user}/paths")).await.json();
    let id = path["items"][1]["id"].as_str().unwrap().to_owned();
    let live = get(app.clone(), &format!("{user}/paths/{id}")).await.json();
    let live: Vec<&str> = (live["timeline"].as_array().unwrap().iter())
        .filter_map(|s| s["name"].as_str())
        .filter(|n| order.contains(n))
        .collect();
    assert_eq!(live, order, "and as read back");
    let undone = review(&app, &user, &react, "suggested").await.json();
    let message = undone["message"].as_str().unwrap();
    assert!(
        message.ends_with("Still in your gap: JavaScript"),
        "{message}"
    );
    assert_eq!(names().await, ["JavaScript", "REST API"]);
}

#[sqlx::test(migrations = false)]
async fn a_finished_suggestion_stays_and_a_skill_the_user_got_leaves_the_list(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    project(&app, &user, "A live chat").await;
    let (redis, jwt) = (skill_id(&pool, "Redis").await, skill_id(&pool, "JWT").await);
    review(&app, &user, &redis, "approved").await;
    post(&app, format!("{user}/paths"), json!({})).await;
    // Every step is done: the whole path, so Redis too.
    sqlx::query(
        "INSERT INTO skill_completions (user_id, skill_id, level_reached, done_at)
         SELECT p.user_id, s.skill_id, 5, now()
         FROM user_path_steps s JOIN user_paths p ON p.id = s.user_path_id
         WHERE s.hours > 0",
    )
    .execute(&pool)
    .await
    .unwrap();
    let late = review(&app, &user, &redis, "rejected").await;
    assert_eq!(late.status, StatusCode::CONFLICT, "{:?}", late.json());
    let known = json!({"skillId": jwt, "name": "JWT", "level": 3, "years": 1});
    let added = post(&app, format!("{user}/skills"), known).await;
    assert!(added.status.is_success(), "{:?}", added.json());
    assert_eq!(suggested(&app, &user).await, ["Redis"]);
}
