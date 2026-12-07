//! Routes 56–57, `…/skills/{skill_id}/checklist-items`: a step's exercise checklist.

use axum::Router;
use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::api::user_gap_item::{ana_elixir, card_ids, gap};
use crate::support::{get, post, put};

/// The checklist of `skill`.
pub async fn list(app: &Router, user: &str, skill: &str) -> Value {
    get(
        app.clone(),
        &format!("{user}/skills/{skill}/checklist-items"),
    )
    .await
    .json()
}

/// Ticks every item of `skill`'s step, then marks it done; returns the completion's status.
pub async fn mark_done(app: &Router, user: &str, skill: &str) -> StatusCode {
    let count = list(app, user, skill).await["checked"]
        .as_array()
        .unwrap()
        .len();
    for item in 0..count {
        let url = format!("{user}/skills/{skill}/checklist-items/{item}");
        put(app, url, json!({"isDone": true})).await;
    }
    post(app, format!("{user}/skills/{skill}/completions"), json!({}))
        .await
        .status
}

#[sqlx::test(migrations = false)]
async fn items_tick_and_untick_until_mark_done_unlocks(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let first = card_ids(&gap(&app, &user).await)[0].clone();
    let before = list(&app, &user, &first).await;
    let count = before["checked"].as_array().unwrap().len();
    assert!(count > 0);
    assert_eq!(before["countText"], format!("0 / {count}"));
    assert_eq!(before["canMarkDone"], false);
    let url = format!("{user}/skills/{first}/checklist-items/0");
    let reply = put(&app, url.clone(), json!({"isDone": true})).await;
    assert_eq!(reply.json(), json!({"id": "0", "isDone": true}));
    put(&app, url.clone(), json!({"isDone": true})).await;
    assert_eq!(list(&app, &user, &first).await["checked"][0], true);
    put(&app, url, json!({"isDone": false})).await;
    assert_eq!(list(&app, &user, &first).await["checked"][0], false);
}

#[sqlx::test(migrations = false)]
async fn unknown_items_skills_and_goals_are_404(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let first = card_ids(&gap(&app, &user).await)[0].clone();
    let url = format!("{user}/skills/{first}/checklist-items/9");
    assert_eq!(
        put(&app, url, json!({"isDone": true})).await.status,
        StatusCode::NOT_FOUND
    );
    let nil = Uuid::nil();
    let reply = get(app.clone(), &format!("{user}/skills/{nil}/checklist-items")).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    let nobody = format!("/api/v1/users/{nil}/skills/{first}/checklist-items");
    assert_eq!(
        get(app.clone(), &nobody).await.status,
        StatusCode::NOT_FOUND
    );
}
