//! Routes 13–15, `/api/v1/users`: create a profile from the onboarding draft, read its header,
//! rename it or change its home stack.

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::ana::{ana_draft, new_user};
use crate::support::in_memory::Store;
use crate::support::{get, memory_app, patch, pg_app, post};

const USERS: &str = "/api/v1/users";

#[tokio::test]
async fn a_draft_becomes_a_profile_with_its_facts() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let reply = post(&app, USERS, ana_draft(&store)).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    let user = reply.json();
    let uri = format!("{USERS}/{}", user["userId"].as_str().unwrap());
    assert_eq!(reply.headers["location"], uri.as_str());
    assert_eq!(
        (&user["displayName"], &user["homeStack"]),
        (&json!("Ana"), &json!("Python / Django"))
    );
    assert_eq!(
        (&user["badges"], &user["badgesToEarn"]),
        (&json!([]), &Value::Null)
    );
    assert_eq!(user["facts"][0]["value"], "6 years");
    assert_eq!(user["facts"][3]["value"], "Python · Strong");
    assert!(
        user["tagline"]
            .as_str()
            .unwrap()
            .starts_with("Choose a goal")
    );
    assert_eq!(get(app, &uri).await.json(), user);
}

#[tokio::test]
async fn a_newcomer_needs_only_a_name() {
    let reply = post(&memory_app(&Store::seeded()), USERS, json!({"name": "Sam"})).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.json()["homeStack"], "");
    assert_eq!(reply.json()["facts"][3]["value"], "None yet");
}

#[tokio::test]
async fn a_skill_brings_the_parents_it_builds_on() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let (js, express) = {
        let s = store.lock();
        (s.skill_named("JavaScript").0, s.skill_named("Express.js").0)
    };
    let skills = json!([{"skillId": express, "level": 4, "years": 2},
        {"skillId": js, "level": 5, "years": 9}]);
    let user = post(&app, USERS, json!({"name": "Sam", "skills": skills})).await;
    let uri = format!("{USERS}/{}/skills", user.json()["userId"].as_str().unwrap());
    let list = get(app, &uri).await.json().to_string();
    for name in ["JavaScript", "Node.js", "Express.js"] {
        assert_eq!(
            list.matches(&format!("\"name\":\"{name}\",")).count(),
            1,
            "{name}"
        );
    }
}

#[tokio::test]
async fn invalid_drafts_name_every_field() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let python = store.lock().skill_named("Python").0;
    let skill = json!({"skillId": python, "level": 0, "years": 61});
    let body = json!({"name": " ", "homeStack": "x".repeat(121), "skills": [skill, skill]});
    let reply = post(&app, USERS, body).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    let fields = &reply.json()["fields"];
    let level = format!("level:{python}");
    let years = format!("years:{python}");
    for field in ["name", "homeStack", "skills", &level, &years] {
        assert!(fields[field].is_string(), "{field}: {fields}");
    }
    let long = post(&app, USERS, json!({"name": "x".repeat(81)})).await;
    assert_eq!(long.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn an_unknown_skill_is_a_404_and_saves_nothing() {
    let store = Store::seeded();
    let skill = json!({"skillId": Uuid::now_v7(), "level": 3, "years": 1});
    let reply = post(
        &memory_app(&store),
        USERS,
        json!({"name": "Ana", "skills": [skill]}),
    )
    .await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_eq!(store.lock().users.len(), 0);
}

#[tokio::test]
async fn unknown_or_malformed_users_are_404_and_400() {
    let app = memory_app(&Store::seeded());
    new_user(&app, "Mia").await;
    let unknown = format!("{USERS}/{}", Uuid::now_v7());
    assert_eq!(
        get(app.clone(), &unknown).await.status,
        StatusCode::NOT_FOUND
    );
    let rename = patch(&app, &unknown, json!({"name": "Bo"})).await;
    assert_eq!(rename.status, StatusCode::NOT_FOUND);
    let malformed = get(app.clone(), "/api/v1/users/nope").await;
    assert_eq!(malformed.status, StatusCode::BAD_REQUEST);
    let own = new_user(&app, "Bo").await;
    let empty = patch(&app, &own, json!({})).await;
    assert_eq!(empty.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_profile_is_renamed_and_its_home_stack_changed_or_cleared() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let created = post(&app, USERS, ana_draft(&store)).await;
    let uri = format!("{USERS}/{}", created.json()["userId"].as_str().unwrap());
    let renamed = patch(&app, &uri, json!({"name": " Ana M. "})).await;
    assert_eq!(renamed.json()["displayName"], "Ana M.");
    let moved = patch(&app, &uri, json!({"homeStack": "Go"})).await.json();
    assert_eq!(
        (&moved["homeStack"], &moved["displayName"]),
        (&json!("Go"), &json!("Ana M."))
    );
    let short = patch(&app, &uri, json!({"homeStack": "Django"}))
        .await
        .json();
    assert_eq!(short["homeStack"], "Python / Django", "stored as its chain");
    let unknown = patch(&app, &uri, json!({"homeStack": "Cobol"})).await;
    assert_eq!(
        unknown.json()["fields"]["homeStack"],
        "Pick your home stack from the list."
    );
    let cleared = patch(&app, &uri, json!({"homeStack": ""})).await;
    assert_eq!(cleared.json()["homeStack"], "");
    let blank = patch(&app, &uri, json!({"name": ""})).await;
    assert_eq!(blank.status, StatusCode::UNPROCESSABLE_ENTITY);
    let long = patch(&app, &uri, json!({"homeStack": "x".repeat(121)})).await;
    assert_eq!(
        long.json()["fields"]["homeStack"],
        "Use at most 120 characters."
    );
}

#[sqlx::test(migrations = false)]
async fn postgres_creates_reads_and_updates_a_profile(pool: PgPool) {
    let app = pg_app(&pool).await;
    let created = post(&app, USERS, ana_draft(&Store::seeded())).await;
    assert_eq!(created.status, StatusCode::CREATED);
    let uri = format!("{USERS}/{}", created.json()["userId"].as_str().unwrap());
    assert_eq!(get(app.clone(), &uri).await.json(), created.json());
    let renamed = patch(&app, &uri, json!({"name": "Ana M."})).await.json();
    assert_eq!(
        (&renamed["displayName"], &renamed["facts"][1]["value"]),
        (&json!("Ana M."), &json!("2"))
    );
    let unknown = format!("{USERS}/{}", Uuid::now_v7());
    assert_eq!(
        get(app.clone(), &unknown).await.status,
        StatusCode::NOT_FOUND
    );
    let rename = patch(&app, &unknown, json!({"name": "Bo"})).await;
    assert_eq!(rename.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_home_stack_needs_its_skills_like_in_the_wizard() {
    let store = Store::seeded();
    let mut draft = ana_draft(&store);
    draft["skills"] = json!([]);
    let app = memory_app(&store);
    let reply = post(&app, USERS, draft).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        reply.json()["fields"]["homeStack"],
        "Enter your years and level for Python and Django."
    );
    let mut short = ana_draft(&store);
    short["homeStack"] = json!("Django");
    let created = post(&app, USERS, short).await.json();
    assert_eq!(
        created["homeStack"], "Python / Django",
        "stored as its chain"
    );
    let mut aiming = ana_draft(&store);
    aiming["goal"] = json!({"type": "stack", "stackId": "elixir"});
    let reply = post(&app, USERS, aiming).await;
    assert_eq!(
        reply.status,
        StatusCode::INTERNAL_SERVER_ERROR,
        "goals need Postgres"
    );
}

#[sqlx::test(migrations = false)]
async fn the_wizards_goal_is_saved_with_the_profile(pool: PgPool) {
    let app = pg_app(&pool).await;
    let mut draft = ana_draft(&Store::seeded());
    draft["goal"] = json!({"type": "role", "roleId": "Wizard", "stackId": "rust"});
    let refused = post(&app, USERS, draft.clone()).await;
    assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        refused.json()["fields"]["goal"],
        "Pick a role from the list."
    );
    let users: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(users, 0, "nothing is saved");
    draft["goal"] = json!({"type": "stack", "stackId": "elixir"});
    let created = post(&app, USERS, draft).await;
    assert_eq!(created.status, StatusCode::CREATED);
    let uri = format!("{USERS}/{}", created.json()["userId"].as_str().unwrap());
    let goals = get(app.clone(), &format!("{uri}/goals")).await.json();
    assert_eq!(goals["items"].as_array().unwrap().len(), 1);
    let goal = &goals["items"][0];
    assert_eq!(goal["isActive"], true);
    assert_eq!(
        (&goal["title"], &goal["typeLabel"]),
        (&json!("Elixir / Phoenix"), &json!("Your goal · New stack"))
    );
}
