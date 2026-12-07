//! Routes 31–34, `/api/v1/users/{user_id}/projects`: a project in a role (inside its years) or
//! on the side; its skills join the profile like a role's.

use axum::{Router, http::StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::ana::ana_draft;
use crate::support::in_memory::Store;
use crate::support::{delete, get, memory_app, pg_app, post, put};

/// Ana with a role at Shopwave (2019–2021) and a role with no company (2022–now); returns her
/// URL and the two role ids.
async fn ana(app: &Router, store: &Store) -> (String, String, String) {
    let user = post(app, "/api/v1/users", ana_draft(store)).await.json();
    let user = format!("/api/v1/users/{}", user["userId"].as_str().unwrap());
    let role = |title: &str, company: &str, start: u16, end: Option<u16>| {
        json!({"title": title, "company": company, "startYear": start, "endYear": end,
               "skills": [], "projects": []})
    };
    post(
        app,
        format!("{user}/roles"),
        role("Backend Engineer", "Shopwave", 2019, Some(2021)),
    )
    .await;
    post(
        app,
        format!("{user}/roles"),
        role("Data Engineer", "", 2022, None),
    )
    .await;
    let roles = get(app.clone(), &format!("{user}/roles")).await.json();
    let id = |i: usize| roles["items"][i]["id"].as_str().unwrap().to_owned();
    (user, id(1), id(0))
}

/// A project with Docker at level 5, in `role` (or on the side).
fn project(store: &Store, role: Option<&str>, start: u16, end: Option<u16>) -> Value {
    let docker = store.lock().skill_named("Docker").0;
    json!({"name": " Checkout ", "summary": "Payments", "startYear": start, "endYear": end,
           "roleId": role, "skills": [{"skillId": docker, "name": "Docker", "level": 5}]})
}

#[tokio::test]
async fn projects_carry_their_role_and_raise_the_profile() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let (user, shopwave, data) = ana(&app, &store).await;
    let uri = format!("{user}/projects");
    let reply = post(
        &app,
        &uri,
        project(&store, Some(&shopwave), 2019, Some(2020)),
    )
    .await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(
        reply.json()["message"],
        "Checkout added · 1 skill added to your profile"
    );
    post(&app, &uri, project(&store, Some(&data), 2023, None)).await;
    let side = post(&app, &uri, project(&store, None, 2010, Some(2010)))
        .await
        .json();
    assert_eq!(side["message"], "Checkout added");
    let list = get(app.clone(), &uri).await.json();
    let items = list["items"].as_array().unwrap();
    let contexts: Vec<_> = items.iter().map(|p| p["context"].clone()).collect();
    assert_eq!(
        contexts,
        [json!("At Shopwave"), json!("As Data Engineer"), Value::Null]
    );
    assert_eq!(
        (&items[0]["name"], &items[0]["period"]),
        (&json!("Checkout"), &json!("2019–2020"))
    );
    assert_eq!(
        (&items[1]["current"], &items[2]["period"]),
        (&json!(true), &json!("2010"))
    );
    assert_eq!(items[0]["skills"][0]["level"], 5);
    assert_eq!(
        (&list["stacks"], &items[0]["origin"]),
        (&json!([]), &Value::Null)
    );
}

#[tokio::test]
async fn a_project_stays_inside_its_role_and_its_role_must_exist() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let (user, shopwave, _) = ana(&app, &store).await;
    let uri = format!("{user}/projects");
    let late = post(&app, &uri, project(&store, Some(&shopwave), 2020, None)).await;
    assert_eq!(
        late.json()["fields"]["endYear"],
        "The role ended in 2021; enter a year up to 2021."
    );
    let gone = Uuid::now_v7().to_string();
    let mut bad = project(&store, Some(&gone), 2020, Some(2020));
    bad["summary"] = json!("x".repeat(301));
    bad["skills"] = json!([{"skillId": "custom-1", "name": "y".repeat(81), "level": 1}]);
    let fields = post(&app, &uri, bad).await.json()["fields"].clone();
    assert_eq!(
        fields["roleId"],
        "This role no longer exists. Pick another one."
    );
    assert_eq!(fields["summary"], "Keep it under 300 characters.");
    assert_eq!(fields["skills"], "Use at most 80 characters.");
    let nobody = format!("/api/v1/users/{}/projects", Uuid::now_v7());
    let reply = post(&app, &nobody, project(&store, None, 2020, None)).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_eq!(
        get(app.clone(), &nobody).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        delete(&app, format!("{nobody}/{gone}")).await.status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn an_update_rewrites_the_project_and_a_delete_removes_it() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let (user, shopwave, _) = ana(&app, &store).await;
    let uri = format!("{user}/projects");
    post(
        &app,
        &uri,
        project(&store, Some(&shopwave), 2019, Some(2020)),
    )
    .await;
    let id = get(app.clone(), &uri).await.json()["items"][0]["id"].clone();
    let one = format!("{uri}/{}", id.as_str().unwrap());
    let mut edit = project(&store, None, 2015, Some(2024));
    edit["name"] = json!("Checkout v2");
    assert_eq!(
        put(&app, &one, edit.clone()).await.json()["message"],
        "Checkout v2 saved · 1 updated"
    );
    let list = get(app.clone(), &uri).await.json();
    assert_eq!(
        (&list["items"][0]["name"], &list["items"][0]["roleId"]),
        (&json!("Checkout v2"), &Value::Null)
    );
    let missing = put(&app, format!("{uri}/{}", Uuid::now_v7()), edit).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert_eq!(delete(&app, &one).await.status, StatusCode::NO_CONTENT);
    assert_eq!(
        delete(&app, &one).await.status,
        StatusCode::NO_CONTENT,
        "idempotent"
    );
    assert_eq!(get(app, &uri).await.json()["items"], json!([]));
}

#[sqlx::test(migrations = false)]
async fn postgres_saves_updates_and_deletes_projects(pool: PgPool) {
    let app = pg_app(&pool).await;
    let store = Store::seeded();
    let (user, shopwave, _) = ana(&app, &store).await;
    let uri = format!("{user}/projects");
    let created = post(
        &app,
        &uri,
        project(&store, Some(&shopwave), 2019, Some(2020)),
    )
    .await;
    assert_eq!(
        created.json()["message"],
        "Checkout added · 1 skill added to your profile"
    );
    let list = get(app.clone(), &uri).await.json();
    assert_eq!(list["items"][0]["context"], "At Shopwave");
    assert_eq!(list["items"][0]["skills"][0]["name"], "Docker");
    let one = format!("{uri}/{}", list["items"][0]["id"].as_str().unwrap());
    let edit = project(&store, None, 2015, Some(2024));
    assert_eq!(
        put(&app, &one, edit.clone()).await.json()["message"],
        "Checkout saved · 1 updated"
    );
    let list = get(app.clone(), &uri).await.json();
    assert_eq!(list["items"][0]["period"], "2015–2024");
    let missing = put(&app, format!("{uri}/{}", Uuid::now_v7()), edit).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert_eq!(delete(&app, &one).await.status, StatusCode::NO_CONTENT);
    assert_eq!(get(app, &uri).await.json()["items"], json!([]));
}

#[tokio::test]
async fn a_full_role_takes_no_more_projects() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let (user, shopwave, _) = ana(&app, &store).await;
    let uri = format!("{user}/projects");
    for _ in 0..10 {
        let reply = post(
            &app,
            &uri,
            project(&store, Some(&shopwave), 2019, Some(2020)),
        )
        .await;
        assert_eq!(reply.status, StatusCode::CREATED);
        assert!(
            reply.headers["location"]
                .to_str()
                .unwrap()
                .starts_with(&format!("{uri}/"))
        );
    }
    let full = post(
        &app,
        &uri,
        project(&store, Some(&shopwave), 2019, Some(2020)),
    )
    .await;
    assert_eq!(
        full.json()["fields"]["roleId"],
        "This role has 10 projects already."
    );
    let first = get(app.clone(), &uri).await.json()["items"][0]["id"].clone();
    let edit = project(&store, Some(&shopwave), 2020, Some(2021));
    let one = format!("{uri}/{}", first.as_str().unwrap());
    assert_eq!(
        put(&app, &one, edit).await.status,
        StatusCode::OK,
        "editing one in it is fine"
    );
}
