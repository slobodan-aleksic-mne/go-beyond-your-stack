//! Route 58, `…/skills/{skill_id}/completions`: marking the current step done, and what the
//! last step finishes.

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use crate::api::skill_checklist_item::mark_done;
use crate::api::user_gap_item::{ana_elixir, card_ids, gap};
use crate::support::{get, post};

#[sqlx::test(migrations = false)]
async fn only_the_current_step_with_its_exercise_done_completes(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let ids = card_ids(&gap(&app, &user).await);
    post(&app, format!("{user}/paths"), json!({})).await;
    let early = post(
        &app,
        format!("{user}/skills/{}/completions", ids[0]),
        json!({}),
    )
    .await;
    assert_eq!(early.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(mark_done(&app, &user, &ids[1]).await, StatusCode::CONFLICT);
    assert_eq!(mark_done(&app, &user, &ids[0]).await, StatusCode::CREATED);
    let again = post(
        &app,
        format!("{user}/skills/{}/completions", ids[0]),
        json!({}),
    )
    .await;
    assert_eq!(
        again.status,
        StatusCode::CREATED,
        "sending it twice is safe"
    );
    let paths = get(app.clone(), &format!("{user}/paths")).await.json();
    let id = paths["items"][0]["id"].as_str().unwrap().to_owned();
    let path = get(app.clone(), &format!("{user}/paths/{id}")).await.json();
    assert_eq!(path["summary"]["doneSteps"], 1);
    let profile = get(app.clone(), &format!("{user}/skills")).await.json();
    assert!(
        !profile.to_string().contains("Elixir syntax"),
        "the level is the user's to set"
    );
}

#[sqlx::test(migrations = false)]
async fn the_last_step_finishes_a_role_goal_into_a_project(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let role = json!({"type": "role", "roleId": "Backend Engineer", "stackId": "rust"});
    post(&app, format!("{user}/goals"), role).await;
    let path = post(&app, format!("{user}/paths"), json!({})).await.json();
    let steps: Vec<String> = (path["timeline"].as_array().unwrap().iter())
        .filter(|i| i["isStep"] == true)
        .map(|i| i["id"].as_str().unwrap().to_owned())
        .collect();
    for id in &steps {
        assert_eq!(
            mark_done(&app, &user, id).await,
            StatusCode::CREATED,
            "{id}"
        );
    }
    let goals = get(app.clone(), &format!("{user}/goals")).await.json();
    assert_eq!(goals["items"][0]["isActive"], false, "finished");
    assert_ne!(goals["items"][0]["finished"], serde_json::Value::Null);
    let projects = get(app.clone(), &format!("{user}/projects")).await.json();
    assert!(
        projects
            .to_string()
            .contains("Learning path: Backend Engineer · Rust / Axum"),
        "{projects}"
    );
    let after = post(
        &app,
        format!("{user}/skills/{}/completions", steps[0]),
        json!({}),
    )
    .await;
    assert_eq!(
        after.status,
        StatusCode::CREATED,
        "a repeat after the end is still safe"
    );
}

#[sqlx::test(migrations = false)]
async fn a_finished_stack_goal_adds_no_project(pool: PgPool) {
    let app = crate::support::pg_app(&pool).await;
    let user = crate::support::ana::new_user(&app, "Mia").await;
    let goal = json!({"type": "stack", "stackId": "rust-lang"});
    post(&app, format!("{user}/goals"), goal).await;
    let path = post(&app, format!("{user}/paths"), json!({})).await.json();
    for item in path["timeline"].as_array().unwrap() {
        if item["isStep"] == true {
            let id = item["id"].as_str().unwrap();
            assert_eq!(mark_done(&app, &user, id).await, StatusCode::CREATED);
        }
    }
    let goals = get(app.clone(), &format!("{user}/goals")).await.json();
    assert_ne!(goals["items"][0]["finished"], serde_json::Value::Null);
    let projects = get(app.clone(), &format!("{user}/projects")).await.json();
    assert_eq!(projects["items"], json!([]));
}
