//! Routes 53 and 54, `…/skills/{skill_id}/quizzes`: the AI's level quiz, written once and
//! stored with its answers; a retry moves the options; 503 when the AI is off or fails.

use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use backend::ports::LlmError;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::api::user_gap_item::{ana_elixir, ana_elixir_on};
use crate::support::llm::Scripted;
use crate::support::{get, patch, pg_app_with, post};

/// Ana's built path: the app, her URL and the step ids (the capstone last).
pub async fn ana_path(app: Router, user: String) -> (Router, String, Vec<String>) {
    let path = post(&app, format!("{user}/paths"), json!({})).await.json();
    let steps: Vec<String> = (path["timeline"].as_array().unwrap().iter())
        .filter(|i| i["isStep"] == true)
        .map(|i| i["id"].as_str().unwrap().to_owned())
        .collect();
    (app, user, steps)
}

/// The step's quiz as `GET …/quizzes` answers it.
pub async fn quiz(app: &Router, user: &str, skill: &str) -> (StatusCode, Value) {
    let reply = get(app.clone(), &format!("{user}/skills/{skill}/quizzes")).await;
    (reply.status, reply.json())
}

#[sqlx::test(migrations = false)]
async fn a_step_gets_five_questions_written_once(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let (app, user, steps) = ana_path(app, user).await;
    let (status, list) = quiz(&app, &user, &steps[0]).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let q = &list["items"][0];
    assert_eq!(q["source"], "ai");
    let levels: Vec<&Value> = q["questions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| &q["level"])
        .collect();
    assert_eq!(levels, [1, 2, 3, 4, 5]);
    let first_id = q["questions"][0]["options"][0]["id"].as_str().unwrap();
    assert!(first_id.starts_with("q1-o"), "{first_id}");
    assert!(
        q["questions"][0].get("answer").is_none(),
        "answers stay in the API"
    );
    assert_eq!(quiz(&app, &user, &steps[0]).await.1, list, "stored");
    let id = q["id"].as_str().unwrap();
    let url = |skill: &str, attempt: &str| format!("{user}/skills/{skill}/quizzes/{id}{attempt}");
    let first = get(app.clone(), &url(&steps[0], "")).await;
    assert_eq!(&first.json(), q);
    let again = get(app.clone(), &url(&steps[0], "?attempt=2")).await.json();
    assert_eq!(again["questions"][0]["text"], q["questions"][0]["text"]);
    assert_ne!(
        again["questions"][0]["options"],
        q["questions"][0]["options"]
    );
    let other = get(app.clone(), &url(&steps[1], "")).await;
    assert_eq!(other.status, StatusCode::NOT_FOUND, "another step's quiz");
    let none = uuid::Uuid::now_v7().to_string();
    let missing = get(
        app.clone(),
        &format!("{user}/skills/{}/quizzes/{none}", steps[0]),
    )
    .await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    let capstone = quiz(&app, &user, steps.last().unwrap()).await;
    assert_eq!(
        capstone.0,
        StatusCode::NOT_FOUND,
        "the capstone has no level"
    );
    patch(
        &app,
        format!("{user}/settings/ai-assistance"),
        json!({"value": false}),
    )
    .await;
    let (status, off) = quiz(&app, &user, &steps[0]).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(
        off["error"]
            .as_str()
            .unwrap()
            .starts_with("AI assistance is off")
    );
    assert_eq!(
        get(app.clone(), &url(&steps[0], "")).await.status,
        StatusCode::SERVICE_UNAVAILABLE
    );
}

#[sqlx::test(migrations = false)]
async fn a_failing_or_rule_breaking_ai_lets_the_user_pick(pool: PgPool) {
    let five_easy = json!({"questions": (0..5).map(|_| json!({
        "level": 1, "question": "Q?", "options": ["a", "b", "c"], "answer": 0
    })).collect::<Vec<_>>()});
    for reply in [
        Err(LlmError::Timeout),
        Ok(five_easy),
        Ok(json!({"questions": "none"})),
    ] {
        let llm = Arc::new(Scripted::new(reply));
        let (app, user) = ana_elixir_on(pg_app_with(&pool, llm.clone()).await).await;
        let (app, user, steps) = ana_path(app, user).await;
        let (status, body) = quiz(&app, &user, &steps[0]).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert!(
            body["error"]
                .as_str()
                .unwrap()
                .starts_with("The AI quiz is unavailable")
        );
        quiz(&app, &user, &steps[0]).await;
        assert_eq!(
            llm.calls(),
            2,
            "nothing is stored, so the next try asks again"
        );
    }
}
