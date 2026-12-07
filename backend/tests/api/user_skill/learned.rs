//! Skills a learning path taught, on Profile: finished work never disappears, whatever the user
//! learns or changes later.

use axum::Router;
use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::api::skill_checklist_item::mark_done;
use crate::support::ana::new_user;
use crate::support::{delete, get, patch, pg_app, post};

/// Chooses the stack goal `stack`, builds its path and finishes it, rating every skill 3.
async fn finish(app: &Router, user: &str, stack: &str) {
    let goal = json!({"type": "stack", "stackId": stack});
    post(app, format!("{user}/goals"), goal).await;
    let path = post(app, format!("{user}/paths"), json!({})).await.json();
    for item in path["timeline"].as_array().unwrap() {
        if item["isStep"] == true {
            let id = item["id"].as_str().unwrap();
            assert_eq!(mark_done(app, user, id).await, StatusCode::CREATED);
            patch(app, format!("{user}/skills/{id}"), json!({"level": 3})).await;
        }
    }
}

/// The rows of the skill list under `filter`.
async fn rows(app: &Router, user: &str, filter: &str) -> Vec<Value> {
    let view = get(app.clone(), &format!("{user}/skills?filter={filter}"))
        .await
        .json();
    (view["groups"].as_array().unwrap().iter())
        .flat_map(|g| g["skills"].as_array().unwrap().clone())
        .collect()
}

/// The skills and badges of each learned stack, and the header's learned count.
async fn learned(app: &Router, user: &str) -> (Vec<(String, usize)>, Vec<u64>, String) {
    let projects = get(app.clone(), &format!("{user}/projects")).await.json();
    let stacks = (projects["stacks"].as_array().unwrap().iter())
        .map(|s| {
            let name = s["name"].as_str().unwrap().to_owned();
            (name, s["skills"].as_array().unwrap().len())
        })
        .collect();
    let profile = get(app.clone(), user).await.json();
    let badges = (profile["badges"].as_array().unwrap().iter())
        .map(|b| b["earned"].as_u64().unwrap())
        .collect();
    let count = profile["facts"][2]["value"].as_str().unwrap().to_owned();
    (stacks, badges, count)
}

#[sqlx::test(migrations = false)]
async fn finished_work_stays_when_more_is_learned_linked_or_removed(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = new_user(&app, "Mia").await;
    finish(&app, &user, "rust-lang").await;
    let (first, _, count) = learned(&app, &user).await;
    let taught = rows(&app, &user, "path").await.len();
    assert_eq!(first[0], ("Rust".to_owned(), taught));
    assert!(taught > 2 && count == taught.to_string());
    // The framework's path builds on the language's: both keep what they taught.
    finish(&app, &user, "rust").await;
    let both = learned(&app, &user).await;
    assert_eq!(both.0[1], first[0], "Rust keeps its skills");
    assert_eq!(both.0[0].0, "Rust / Axum");
    let all = rows(&app, &user, "path").await;
    assert_eq!(all.len(), taught + both.0[0].1);
    assert_eq!(
        both.2,
        all.len().to_string(),
        "the header agrees with the list"
    );
    // Linking a learned skill to a job puts it on the profile too, listed once.
    let axum = all.iter().find(|r| r["name"] == "Axum").unwrap();
    let id = axum["skillId"].as_str().unwrap();
    let role = json!({"title": "Backend Engineer", "company": "", "startYear": 2026, "endYear": null,
        "skills": [{"skillId": id, "name": "Axum", "level": 3}], "projects": []});
    let saved = post(&app, format!("{user}/roles"), role).await;
    assert_eq!(saved.status, StatusCode::CREATED, "{:?}", saved.json());
    assert_eq!(learned(&app, &user).await, both);
    let named = async |filter: &str| {
        let rows = rows(&app, &user, filter).await;
        rows.iter().filter(|r| r["name"] == "Axum").count()
    };
    assert_eq!((named("all").await, named("path").await), (1, 1));
    assert_eq!(named("experience").await, 1);
    // Taking it off the profile again leaves the learned skill.
    delete(&app, format!("{user}/skills/{id}")).await;
    assert_eq!(learned(&app, &user).await, both);
    assert_eq!((named("path").await, named("experience").await), (1, 0));
    let again = delete(&app, format!("{user}/skills/{id}")).await;
    assert_eq!(
        again.status,
        StatusCode::NOT_FOUND,
        "nothing left to remove"
    );
    // Its level is still the user's to change.
    patch(&app, format!("{user}/skills/{id}"), json!({"level": 5})).await;
    let axum = rows(&app, &user, "path").await;
    let axum = axum.iter().find(|r| r["name"] == "Axum").unwrap();
    assert_eq!(axum["level"], 5);
}

#[sqlx::test(migrations = false)]
async fn an_unrated_skill_waits_and_a_lost_stack_breaks_nothing(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = new_user(&app, "Mia").await;
    let goal = json!({"type": "stack", "stackId": "rust-lang"});
    post(&app, format!("{user}/goals"), goal).await;
    let path = post(&app, format!("{user}/paths"), json!({})).await.json();
    let first = path["timeline"][0]["id"].as_str().unwrap();
    mark_done(&app, &user, first).await;
    assert_eq!(rows(&app, &user, "path").await.len(), 0, "no level yet");
    patch(&app, format!("{user}/skills/{first}"), json!({"level": 2})).await;
    assert_eq!(rows(&app, &user, "path").await.len(), 1);
    sqlx::query("UPDATE user_goals SET stack_id = 'cobol'")
        .execute(&pool)
        .await
        .unwrap();
    let profile = get(app.clone(), &user).await;
    assert_eq!(profile.status, StatusCode::OK, "the profile still opens");
}

#[sqlx::test(migrations = false)]
async fn a_role_on_a_finished_stack_finishes_too(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = new_user(&app, "Mia").await;
    finish(&app, &user, "rust-lang").await;
    // An empty profile carries nothing over, so no badge says it did; the dialog agrees.
    let profile = get(app.clone(), &user).await.json();
    let badge = &profile["badges"][0];
    assert!(
        !badge["hint"].as_str().unwrap().contains("Bridge"),
        "{badge}"
    );
    let path = badge["pathId"].as_str().unwrap();
    let dialog = get(app.clone(), &format!("{user}/paths/{path}/badges"))
        .await
        .json();
    assert_eq!(dialog["earned"], badge["earned"]);
    // Choosing it again leaves nothing to learn.
    let again = json!({"type": "stack", "stackId": "rust-lang"});
    post(&app, format!("{user}/goals"), again).await;
    let empty = post(&app, format!("{user}/paths"), json!({})).await;
    assert_eq!(empty.status, StatusCode::CONFLICT);
    // The capstone is done already; the role's last skill still finishes the goal.
    let role = json!({"type": "role", "roleId": "Engineering Manager", "stackId": "rust-lang"});
    post(&app, format!("{user}/goals"), role).await;
    let gap = get(app.clone(), &format!("{user}/gap-items")).await.json();
    let missing = gap["missing"]["items"].as_array().unwrap().clone();
    assert_eq!(missing.len(), 3, "only what the role adds");
    post(&app, format!("{user}/paths"), json!({})).await;
    for skill in &missing {
        let id = skill["skillId"].as_str().unwrap();
        assert_eq!(mark_done(&app, &user, id).await, StatusCode::CREATED);
    }
    let goals = get(app.clone(), &format!("{user}/goals")).await.json();
    assert_ne!(goals["items"][0]["finished"], Value::Null);
    let own = json!({"skillId": null, "name": "Celery", "level": 3, "years": 2, "parents": []});
    post(&app, format!("{user}/skills"), own).await;
    let older = get(app.clone(), &format!("{user}/paths/{path}/badges")).await;
    assert_eq!(
        older.json()["earned"],
        dialog["earned"],
        "the first path keeps its own"
    );
    let projects = get(app, &format!("{user}/projects")).await.json();
    assert_eq!(
        projects["items"].as_array().unwrap().len(),
        1,
        "saved as a project"
    );
}
