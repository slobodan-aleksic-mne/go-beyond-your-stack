//! Ana's fixtures (AGENTS.md "Demo data"): the onboarding draft and helpers to create users.

use axum::Router;
use serde_json::{Value, json};

use super::in_memory::Store;
use super::post;

/// The onboarding draft for Ana with Python 4 (6 years) and Django 4 (5 years).
pub fn ana_draft(store: &Store) -> Value {
    let tables = store.lock();
    let skill = |name, level, years| {
        let id = tables.skill_named(name).0;
        json!({"skillId": id, "name": name, "level": level, "years": years})
    };
    json!({
        "name": "  Ana ",
        "homeStack": "Python / Django",
        "skills": [skill("Python", 4, 6), skill("Django", 4, 5)],
        "goal": null, "cv": null, "confirmed": []
    })
}

/// Creates a user named `name` with no skills and returns their URL.
pub async fn new_user(app: &Router, name: &str) -> String {
    let created = post(app, "/api/v1/users", json!({ "name": name })).await;
    format!(
        "/api/v1/users/{}",
        created.json()["userId"].as_str().unwrap()
    )
}
