//! Route 38, `/api/v1/users/{user_id}/goal-options`: the goal stacks from the user's home stack,
//! project ideas and the home stack.

use axum::http::StatusCode;
use uuid::Uuid;

use crate::support::ana::{ana_draft, new_user};
use crate::support::in_memory::Store;
use crate::support::{get, memory_app, post};

#[tokio::test]
async fn the_options_leave_out_the_home_stack_and_measure_from_it() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let user = post(&app, "/api/v1/users", ana_draft(&store)).await.json();
    let uri = format!(
        "/api/v1/users/{}/goal-options",
        user["userId"].as_str().unwrap()
    );
    let options = get(app.clone(), &uri).await.json();
    assert_eq!(options["homeStack"], "Python / Django");
    assert_eq!(options["projectExamples"].as_array().unwrap().len(), 3);
    let stacks = options["stacks"].as_array().unwrap();
    assert!(
        stacks
            .iter()
            .all(|s| !s["label"].as_str().unwrap().starts_with("Python"))
    );
    let elixir = stacks.iter().find(|s| s["value"] == "elixir").unwrap();
    assert!(
        elixir["hint"]
            .as_str()
            .unwrap()
            .contains("Far · 38% head start"),
        "{elixir}"
    );
}

#[tokio::test]
async fn without_a_home_stack_every_stack_is_offered_and_unknown_users_are_404() {
    let app = memory_app(&Store::seeded());
    let user = new_user(&app, "Mia").await;
    let options = get(app.clone(), &format!("{user}/goal-options"))
        .await
        .json();
    assert_eq!(options["homeStack"], "");
    let stacks = options["stacks"].as_array().unwrap();
    assert!(stacks.iter().any(|s| s["label"] == "Python / Django"));
    let nobody = format!("/api/v1/users/{}/goal-options", Uuid::nil());
    assert_eq!(get(app, &nobody).await.status, StatusCode::NOT_FOUND);
}
