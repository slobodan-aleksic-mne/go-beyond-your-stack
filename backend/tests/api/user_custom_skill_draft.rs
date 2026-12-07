//! Route 26, `…/custom-skill-drafts`: the AI's draft for a custom skill (or the labelled
//! template), and adding the skill to the gap with it (`POST …/gap-items`).

use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use backend::ports::LlmError;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::api::user_gap_item::{ana_elixir, ana_elixir_on, gap};
use crate::support::ana::new_user;
use crate::support::llm::Scripted;
use crate::support::{get, patch, pg_app, pg_app_with, post};

/// The draft for `body`, which must answer 200.
async fn draft(app: &Router, user: &str, body: Value) -> Value {
    let reply = post(app, format!("{user}/custom-skill-drafts"), body).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.json());
    reply.json()
}

/// Every stored draft's source, oldest first, and whether a gap item uses it.
async fn sources(pool: &PgPool) -> Vec<(String, bool)> {
    sqlx::query_as(
        "SELECT d.source, EXISTS (SELECT 1 FROM user_gap_items g
             WHERE g.user_custom_skill_draft_id = d.id)
         FROM user_custom_skill_drafts d ORDER BY d.created_at, d.id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// The gap card named `name`, if any.
async fn card(app: &Router, user: &str, name: &str) -> Option<Value> {
    let view = gap(app, user).await;
    let cards = view["groups"].as_array().unwrap().iter();
    cards
        .flat_map(|g| g["cards"].as_array().unwrap().clone())
        .find(|c| c["name"] == name)
}

#[sqlx::test(migrations = false)]
async fn the_ai_drafts_a_skill_on_the_graph_and_it_becomes_the_step(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let d = draft(
        &app,
        &user,
        json!({"name": " Oban  jobs ", "note": "background jobs"}),
    )
    .await;
    assert_eq!(
        (&d["name"], &d["source"], &d["notice"]),
        (&json!("Oban jobs"), &json!("ai"), &Value::Null)
    );
    assert_eq!(d["prerequisites"][0]["name"], "Elixir");
    assert_eq!(d["placement"]["label"], "Tier 2 · Core");
    assert!(
        d["placement"]["reason"]
            .as_str()
            .unwrap()
            .starts_with("It builds on Elixir")
    );
    assert_eq!(d["effortText"], "About 5 hours · target level 3");
    assert!(
        card(&app, &user, "Oban jobs").await.is_none(),
        "nothing added yet"
    );
    let mut add = json!({"name": "Oban jobs", "custom": true, "draftId": d["draftId"]});
    add["description"] = d["description"].clone();
    add["checklist"] = json!(["Set it up", "One job runs"]);
    let reply = post(&app, format!("{user}/gap-items"), add).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.json());
    assert_eq!(
        sources(&pool).await,
        [("ai".to_owned(), false), ("user".to_owned(), true)],
        "the checklist was changed: a new draft, the AI's kept as it was"
    );
    let oban = card(&app, &user, "Oban jobs").await.unwrap();
    post(&app, format!("{user}/paths"), json!({})).await;
    let skill = oban["skillId"].as_str().unwrap();
    let c = get(app.clone(), &format!("{user}/skills/{skill}/contents"))
        .await
        .json();
    assert_eq!(
        c["items"][0]["exercise"]["items"],
        json!(["Set it up", "One job runs"])
    );
}

#[sqlx::test(migrations = false)]
async fn without_the_ai_the_template_is_labelled(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    patch(
        &app,
        format!("{user}/settings/ai-assistance"),
        json!({"value": false}),
    )
    .await;
    let d = draft(&app, &user, json!({"name": "Oban"})).await;
    assert_eq!(d["source"], "fallback");
    assert!(
        d["notice"]
            .as_str()
            .unwrap()
            .starts_with("AI coach unavailable")
    );
    assert_eq!(d["checklist"].as_array().unwrap().len(), 3);
    assert_eq!(
        d["description"],
        "Oban: a custom skill for your Elixir / Phoenix goal."
    );
}

#[sqlx::test(migrations = false)]
async fn a_failing_or_rule_breaking_ai_falls_back(pool: PgPool) {
    for reply in [Err(LlmError::Timeout), Ok(json!({"description": "x"}))] {
        let llm = Arc::new(Scripted::new(reply));
        let (app, user) = ana_elixir_on(pg_app_with(&pool, llm.clone()).await).await;
        let d = draft(&app, &user, json!({"name": "Oban"})).await;
        assert_eq!(d["source"], "fallback");
        assert_eq!(llm.calls(), 1);
    }
}

#[sqlx::test(migrations = false)]
async fn bad_input_is_422_and_no_goal_is_404(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let url = format!("{user}/custom-skill-drafts");
    let blank = post(&app, url.clone(), json!({"name": " "})).await;
    assert_eq!(blank.status, StatusCode::UNPROCESSABLE_ENTITY);
    let long = json!({"name": "Oban", "note": "x".repeat(2_001)});
    let reply = post(&app, url, long).await;
    assert_eq!(
        reply.json()["fields"]["note"],
        "Use at most 2000 characters."
    );
    let k8s = draft(&app, &user, json!({"name": "Kubernetes"})).await;
    assert_eq!(
        k8s["source"], "ai",
        "a graph skill's draft never needs itself"
    );
    let nobody = new_user(&pg_app(&pool).await, "Sam").await;
    let reply = post(
        &app,
        format!("{nobody}/custom-skill-drafts"),
        json!({"name": "Oban"}),
    )
    .await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = false)]
async fn the_users_own_words_need_no_draft_but_must_keep_the_rules(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let items = format!("{user}/gap-items");
    let few =
        json!({"name": "Nerves", "custom": true, "description": "Firmware", "checklist": ["one"]});
    let reply = post(&app, items.clone(), few).await;
    assert_eq!(
        reply.json()["fields"]["checklist"],
        "Add 2 to 5 checklist items."
    );
    let gone = json!({"name": "Nerves", "custom": true, "draftId": uuid::Uuid::now_v7()});
    assert_eq!(
        post(&app, items.clone(), gone).await.status,
        StatusCode::NOT_FOUND
    );
    let bad = json!({"name": "Nerves", "custom": true, "draftId": "nope"});
    assert_eq!(
        post(&app, items.clone(), bad).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let preview = json!({"action": "add", "skill": {"name": "Nerves", "custom": true, "description": "Firmware", "checklist": ["a", "b"]}});
    let reply = post(&app, format!("{user}/gap-previews"), preview).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.json());
    let drafts: i64 = sqlx::query_scalar("SELECT count(*) FROM user_custom_skill_drafts")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(drafts, 0, "a preview stores nothing");
    let own = json!({"name": "Nerves", "custom": true, "description": "Firmware", "checklist": ["a", "b"]});
    assert_eq!(
        post(&app, items.clone(), own).await.status,
        StatusCode::CREATED
    );
    let source: String = sqlx::query_scalar("SELECT source FROM user_custom_skill_drafts")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(source, "user");
    let graph =
        json!({"name": "kubernetes", "custom": true, "description": "x", "checklist": ["a", "b"]});
    assert_eq!(post(&app, items, graph).await.status, StatusCode::CREATED);
    let drafts: i64 = sqlx::query_scalar("SELECT count(*) FROM user_custom_skill_drafts")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(drafts, 1, "a graph skill keeps no draft");
}

#[sqlx::test(migrations = false)]
async fn keeping_the_ais_words_keeps_its_label(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let d = draft(&app, &user, json!({"name": "Oban"})).await;
    let add = json!({"name": "Oban", "custom": true, "draftId": d["draftId"],
        "description": d["description"], "checklist": d["checklist"]});
    let reply = post(&app, format!("{user}/gap-items"), add).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    let source: String = sqlx::query_scalar("SELECT source FROM user_custom_skill_drafts")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(source, "ai");
    let other = draft(&app, &user, json!({"name": "Absinthe"})).await;
    let bare = json!({"name": "Absinthe", "custom": true, "draftId": other["draftId"]});
    let reply = post(&app, format!("{user}/gap-items"), bare).await;
    assert_eq!(reply.status, StatusCode::CREATED, "the draft as it is");
}

#[sqlx::test(migrations = false)]
async fn a_draft_is_only_used_for_its_own_skill_and_never_changed_by_a_refused_add(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let items = format!("{user}/gap-items");
    let d = draft(&app, &user, json!({"name": "Oban"})).await;
    let wrong = json!({"name": "Broadway", "custom": true, "draftId": d["draftId"]});
    let reply = post(&app, items.clone(), wrong).await;
    assert_eq!(
        reply.json()["fields"]["draftId"],
        "This draft is for another skill."
    );
    new_user(&pg_app(&pool).await, "Sam").await;
    let theirs = uuid::Uuid::now_v7();
    sqlx::query(
        "INSERT INTO user_custom_skill_drafts (id, user_id, name, source, description,
             prerequisite_ids, prerequisite_names, prerequisite_reasons, hours, transfer_note,
             checklist)
         SELECT $1, id, 'Oban', 'ai', 'd', '{}', '{}', '{}', 4, 't', '{a,b}'
         FROM users WHERE name = 'Sam'",
    )
    .bind(theirs)
    .execute(&pool)
    .await
    .unwrap();
    let stolen = json!({"name": "Oban", "custom": true, "draftId": theirs});
    let reply = post(&app, items.clone(), stolen).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND, "another user's draft");
    let edited = json!({"name": "oban", "custom": true, "draftId": d["draftId"],
        "description": "My own words", "checklist": ["a", "b"]});
    let preview = json!({"action": "add", "skill": edited});
    let reply = post(&app, format!("{user}/gap-previews"), preview).await;
    assert_eq!(reply.status, StatusCode::OK, "{:?}", reply.json());
    let before = sources(&pool).await;
    assert_eq!(before.len(), 2, "the preview stored nothing");
    let reply = post(&app, items.clone(), edited.clone()).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{:?}", reply.json());
    let after = sources(&pool).await;
    let again = post(&app, items, edited).await;
    assert_eq!(again.status, StatusCode::CONFLICT, "already in the gap");
    assert_eq!(sources(&pool).await, after, "a refused add stores nothing");
    assert_eq!(after.len(), 3);
}

#[test]
fn a_users_draft_reads_as_theirs() {
    use backend::api::dto::user_custom_skill_draft::{DraftSource, UserCustomSkillDraft};
    use backend::domain::UserCustomSkillDraftId;
    use backend::domain::user_custom_skill_draft::{self as d, CustomDraft, DraftContext};
    let ctx = DraftContext {
        target: "Elixir".into(),
        home: None,
        basics: None,
    };
    let draft = CustomDraft {
        id: UserCustomSkillDraftId::new(),
        name: "Oban".into(),
        source: d::DraftSource::User,
        details: d::template("Oban", &ctx),
    };
    let dto = UserCustomSkillDraft::from(draft);
    assert_eq!((dto.source, dto.notice), (DraftSource::User, None));
}
