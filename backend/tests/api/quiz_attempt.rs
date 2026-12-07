//! Route 55, `…/quizzes/{quiz_id}/attempts`: the API scores the answers, one level per right
//! answer and never below 1; the model never scores.

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::api::skill_quiz::{ana_path, quiz};
use crate::api::user_gap_item::ana_elixir;
use crate::support::{patch, post};

/// The fake model's right option per question.
const RIGHT: [usize; 5] = [0, 1, 2, 0, 1];

/// Answers with the first `right` questions right and the rest wrong.
fn answers(right: usize) -> Value {
    let pick = |i: usize| {
        if i < right {
            RIGHT[i]
        } else {
            (RIGHT[i] + 1) % 3
        }
    };
    let map: serde_json::Map<String, Value> = (0..5)
        .map(|i| {
            (
                format!("q{}", i + 1),
                json!(format!("q{}-o{}", i + 1, pick(i))),
            )
        })
        .collect();
    json!({ "answers": map })
}

#[sqlx::test(migrations = false)]
async fn the_score_sets_the_level(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let (app, user, steps) = ana_path(app, user).await;
    let id = quiz(&app, &user, &steps[0]).await.1["items"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let url = format!("{user}/skills/{}/quizzes/{id}/attempts", steps[0]);
    let all = post(&app, url.clone(), answers(5)).await;
    assert_eq!(all.status, StatusCode::CREATED);
    let all = all.json();
    assert_eq!(
        (
            all["correct"].clone(),
            all["total"].clone(),
            all["suggestedLevel"].clone()
        ),
        (json!(5), json!(5), json!(5))
    );
    assert_eq!(all["items"][2]["rightOptionId"], "q3-o2");
    assert_eq!(all["items"][2]["explanation"], "It removes repeated code.");
    let three = post(&app, url.clone(), answers(3)).await.json();
    assert_eq!(
        (
            three["correct"].clone(),
            three["items"][4]["correct"].clone()
        ),
        (json!(3), json!(false))
    );
    patch(
        &app,
        format!("{user}/settings/ai-assistance"),
        json!({"value": false}),
    )
    .await;
    let none = post(&app, url.clone(), answers(0)).await.json();
    assert_eq!(
        none["suggestedLevel"], 1,
        "never below 1, and no AI needed to score"
    );
    let mut partial = answers(5);
    partial["answers"].as_object_mut().unwrap().remove("q4");
    let reply = post(&app, url.clone(), partial).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        reply.json()["fields"]["answers"],
        "Answer every question first."
    );
    let other = uuid::Uuid::now_v7();
    let unknown = format!("{user}/skills/{}/quizzes/{other}/attempts", steps[0]);
    assert_eq!(
        post(&app, unknown, answers(5)).await.status,
        StatusCode::NOT_FOUND
    );
}
