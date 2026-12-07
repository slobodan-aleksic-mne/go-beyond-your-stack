//! Route 44, `/api/v1/users/{user_id}/gap-previews`: what a gap edit would do to the built path.

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::api::user_gap_item::{ana_elixir, card_ids, finish_step, gap, skill_id};
use crate::support::{get, post};

#[sqlx::test(migrations = false)]
async fn before_the_path_is_built_there_is_nothing_to_preview(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let ids = card_ids(&gap(&app, &user).await);
    let body = json!({"action": "remove", "skillId": ids[5]});
    let reply = post(&app, format!("{user}/gap-previews"), body).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json(), Value::Null);
}

#[sqlx::test(migrations = false)]
async fn a_preview_shows_the_next_version_and_writes_nothing(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let ids = card_ids(&gap(&app, &user).await);
    post(&app, format!("{user}/paths"), json!({})).await;
    finish_step(&pool, &user, &ids[0]).await;
    let body = json!({"action": "remove", "skillId": ids[5]});
    let change = post(&app, format!("{user}/gap-previews"), body)
        .await
        .json();
    assert_eq!(change["version"], "v1 → v2");
    assert_eq!(change["removed"].as_array().unwrap().len(), 1);
    assert_eq!(change["kept"].as_array().unwrap().len(), 1);
    let k8s = skill_id(&pool, "Kubernetes").await;
    let body = json!({"action": "add", "skillId": k8s});
    let change = post(&app, format!("{user}/gap-previews"), body)
        .await
        .json();
    assert_ne!(change["added"], json!([]));
    assert!(change["hoursDelta"].as_str().unwrap().starts_with('+'));
    let body = json!({"action": "add", "name": "Nerves firmware", "custom": true});
    let change = post(&app, format!("{user}/gap-previews"), body)
        .await
        .json();
    assert_eq!(change["added"][0], "Nerves firmware");
    let paths = get(app.clone(), &format!("{user}/paths")).await.json();
    assert_eq!(paths["items"].as_array().unwrap().len(), 1);
    assert!(!gap(&app, &user).await.to_string().contains("Nerves"));
}

#[sqlx::test(migrations = false)]
async fn refused_edits_and_unknown_actions_answer_as_the_edit_would(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let ids = card_ids(&gap(&app, &user).await);
    post(&app, format!("{user}/paths"), json!({})).await;
    finish_step(&pool, &user, &ids[0]).await;
    let url = format!("{user}/gap-previews");
    let finished = json!({"action": "remove", "skillId": ids[0]});
    assert_eq!(
        post(&app, &url, finished).await.status,
        StatusCode::CONFLICT
    );
    let custom = json!({"action": "remove", "name": "Zig"});
    let status = post(&app, &url, custom).await.status;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let odd = json!({"action": "rename", "skillId": ids[1]});
    let status = post(&app, &url, odd).await.status;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}
