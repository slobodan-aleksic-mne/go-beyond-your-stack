//! Routes 45–48, `/api/v1/users/{user_id}/paths`: building the path, its versions, the view
//! and the change note.

mod concurrent;

use axum::http::StatusCode;
use backend::domain::{SkillId, UserId};
use backend::ports::SkillCompletionRepository;
use backend::repositories::postgres::PgSkillCompletionRepository;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::api::user_gap_item::{ana_elixir, card_ids, finish_step, gap};
use crate::support::{delete, get, patch, post};

#[sqlx::test(migrations = false)]
async fn building_the_path_saves_version_one_once(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    assert_eq!(
        get(app.clone(), &format!("{user}/paths")).await.json(),
        json!({"items": []})
    );
    let reply = post(&app, format!("{user}/paths"), json!({})).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    let path = reply.json();
    let id = path["id"].as_str().unwrap();
    assert_eq!(
        reply.headers["location"].to_str().unwrap(),
        format!("{user}/paths/{id}")
    );
    assert_eq!(path["versionNumber"], 1);
    assert_eq!(path["orderSource"], "graph");
    assert_eq!(path["notesSource"], "ai");
    assert_eq!(path["summary"]["doneSteps"], 0);
    assert_eq!(path["summary"]["totalSteps"], 9);
    assert_eq!(path["changeNote"], serde_json::Value::Null);
    assert!(
        path["continueStep"]["label"]
            .as_str()
            .unwrap()
            .starts_with("Continue")
    );
    assert_ne!(path["tiers"], json!([]));
    assert_ne!(path["timeline"], json!([]));
    let again = post(&app, format!("{user}/paths"), json!({})).await;
    assert_eq!(again.status, StatusCode::CONFLICT);
    let list = get(app.clone(), &format!("{user}/paths")).await.json();
    assert_eq!(
        list["items"][0],
        json!({"id": id, "versionNumber": 1, "isActive": true})
    );
}

#[sqlx::test(migrations = false)]
async fn a_replan_shows_its_change_until_it_is_seen(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let ids = card_ids(&gap(&app, &user).await);
    post(&app, format!("{user}/paths"), json!({})).await;
    finish_step(&pool, &user, &ids[0]).await;
    delete(&app, format!("{user}/gap-items/{}", ids[5])).await;
    let list = get(app.clone(), &format!("{user}/paths")).await.json();
    let v2 = list["items"][1]["id"].as_str().unwrap().to_owned();
    let url = format!("{user}/paths/{v2}");
    let path = get(app.clone(), &url).await.json();
    assert_eq!(path["versionNumber"], 2);
    assert_eq!(path["summary"]["doneSteps"], 1);
    assert!(path["changeNote"].as_str().unwrap().contains("1 → 2"));
    let unseen = patch(&app, url.clone(), json!({"isChangeSeen": false})).await;
    assert_eq!(unseen.status, StatusCode::UNPROCESSABLE_ENTITY);
    let seen = patch(&app, url.clone(), json!({"isChangeSeen": true})).await;
    assert_eq!(seen.json(), json!({"id": v2, "isChangeSeen": true}));
    assert_eq!(
        get(app.clone(), &url).await.json()["changeNote"],
        serde_json::Value::Null
    );
}

#[sqlx::test(migrations = false)]
async fn unknown_versions_and_goals_without_a_path_are_404(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let nil = Uuid::nil();
    let url = format!("{user}/paths/{nil}");
    assert_eq!(get(app.clone(), &url).await.status, StatusCode::NOT_FOUND);
    post(&app, format!("{user}/paths"), json!({})).await;
    assert_eq!(get(app.clone(), &url).await.status, StatusCode::NOT_FOUND);
    let reply = patch(&app, url, json!({"isChangeSeen": true})).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    let nobody = format!("/api/v1/users/{nil}/paths");
    assert_eq!(
        get(app.clone(), &nobody).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        post(&app, nobody, json!({})).await.status,
        StatusCode::NOT_FOUND
    );
}

/// The user id in `url`.
fn user_id(url: &str) -> UserId {
    UserId(url.rsplit('/').next().unwrap().parse().unwrap())
}

#[sqlx::test(migrations = false)]
async fn a_ticked_item_marks_the_current_step_in_progress(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let ids = card_ids(&gap(&app, &user).await);
    post(&app, format!("{user}/paths"), json!({})).await;
    let first = SkillId(ids[0].parse().unwrap());
    let completions = PgSkillCompletionRepository::new(pool.clone());
    completions
        .tick(user_id(&user), first, 0, true)
        .await
        .unwrap();
    let view = gap(&app, &user).await;
    assert_eq!(view["groups"][0]["cards"][0]["stateTone"], "progress");
    let list = get(app.clone(), &format!("{user}/paths")).await.json();
    let id = list["items"][0]["id"].as_str().unwrap().to_owned();
    let path = get(app.clone(), &format!("{user}/paths/{id}")).await.json();
    assert_eq!(path["tiers"][0]["steps"][0]["status"], "in_progress");
}

#[sqlx::test(migrations = false)]
async fn with_only_the_capstone_left_and_then_none_the_gap_locks(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let created = post(&app, format!("{user}/paths"), json!({})).await.json();
    let url = format!("{user}/paths/{}", created["id"].as_str().unwrap());
    let steps: Vec<String> = (created["timeline"].as_array().unwrap().iter())
        .filter(|i| i["isStep"] == true)
        .map(|i| i["id"].as_str().unwrap().to_owned())
        .collect();
    let (capstone, rest) = steps.split_last().unwrap();
    let title = async || gap(&app, &user).await["missing"]["title"].clone();
    let (last, most) = rest.split_last().unwrap();
    for id in most {
        finish_step(&pool, &user, id).await;
    }
    assert_eq!(title().await, "1 skill missing for Elixir / Phoenix");
    finish_step(&pool, &user, last).await;
    assert_eq!(title().await, "No skills missing for Elixir / Phoenix");
    let path = get(app.clone(), &url).await.json();
    assert_eq!(path["weekPlan"], serde_json::Value::Null);
    assert_eq!(path["summary"]["weeksLeft"], "the capstone is left");
    let line = path["timeline"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(
        (line["state"].as_str(), line["caption"].as_str()),
        (Some("goal"), Some("Now"))
    );
    finish_step(&pool, &user, capstone).await;
    let view = gap(&app, &user).await;
    assert!(view["lockNote"].as_str().unwrap().contains("complete"));
    let reply = delete(&app, format!("{user}/gap-items/{}", rest[0])).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    let reply = post(&app, format!("{user}/gap-items"), json!({"name": "Nerves"})).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = false)]
async fn an_add_before_anything_is_done_loses_nothing(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let ids = card_ids(&gap(&app, &user).await);
    post(&app, format!("{user}/paths"), json!({})).await;
    let body = json!({"action": "add", "name": "Nerves", "custom": true});
    let change = post(&app, format!("{user}/gap-previews"), body)
        .await
        .json();
    assert_eq!(change["kept"], json!([]));
    let reply = post(&app, format!("{user}/gap-items"), json!({"name": "Nerves"})).await;
    assert!(
        reply.json()["message"]
            .as_str()
            .unwrap()
            .contains("version 2")
    );
    finish_step(&pool, &user, &ids[0]).await;
    finish_step(&pool, &user, &ids[1]).await;
    let body = json!({"action": "remove", "skillId": ids[5]});
    let change = post(&app, format!("{user}/gap-previews"), body)
        .await
        .json();
    assert_eq!(change["kept"].as_array().unwrap().len(), 2);
}
