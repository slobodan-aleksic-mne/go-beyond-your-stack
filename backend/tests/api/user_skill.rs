//! Routes 21–24, `/api/v1/users/{user_id}/skills`: the Profile skills panel; adding a skill
//! brings the parents it builds on, removing one removes what builds on it.

mod learned;

use axum::{Router, http::StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::ana::ana_draft;
use crate::support::in_memory::Store;
use crate::support::{delete, get, memory_app, patch, pg_app, post};

/// Ana with Python and Django; returns her skills URL.
async fn ana(app: &Router, store: &Store) -> String {
    let user = post(app, "/api/v1/users", ana_draft(store)).await.json();
    format!("/api/v1/users/{}/skills", user["userId"].as_str().unwrap())
}

/// The skill names per group, in order.
fn groups(list: &Value) -> Vec<(String, Vec<String>)> {
    let name = |row: &Value| row["name"].as_str().unwrap().to_owned();
    let groups = list["groups"].as_array().unwrap();
    groups
        .iter()
        .map(|g| {
            (
                g["id"].as_str().unwrap().to_owned(),
                g["skills"].as_array().unwrap().iter().map(name).collect(),
            )
        })
        .collect()
}

fn id(store: &Store, name: &str) -> Uuid {
    store.lock().skill_named(name).0
}

#[tokio::test]
async fn the_panel_groups_rows_and_warns_before_removing_a_parent() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let list = get(app.clone(), &ana(&app, &store).await).await.json();
    assert_eq!(
        groups(&list),
        [
            ("languages".into(), vec!["Python".into()]),
            ("frameworks".into(), vec!["Django".into()])
        ]
    );
    let python = &list["groups"][0]["skills"][0];
    assert_eq!(
        python["removeWarning"],
        "Django builds on it and will be removed too."
    );
    assert_eq!(
        (&python["levelWord"], &python["yearsEditable"]),
        (&json!("Strong"), &json!(true))
    );
    assert_eq!(list["groups"][0]["meta"], "1 skill");
    assert_eq!(list["quickAdd"]["label"], "Common for Django developers");
    assert_eq!(list["quickAdd"]["skills"].as_array().unwrap().len(), 4);
    assert_eq!(
        list["sorts"][1],
        json!({"id": "years", "label": "Most years"})
    );
    assert_eq!(list["levelWords"][4], "Expert");
}

#[tokio::test]
async fn a_newcomer_is_offered_the_common_tools() {
    let app = memory_app(&Store::seeded());
    let user = post(&app, "/api/v1/users", json!({"name": "Sam"}))
        .await
        .json();
    let uri = format!("/api/v1/users/{}/skills", user["userId"].as_str().unwrap());
    let list = get(app, &uri).await.json();
    assert_eq!(list["groups"], json!([]));
    assert_eq!(list["quickAdd"]["label"], "Common for developers");
    assert_eq!(list["quickAdd"]["skills"][0]["name"], "Git");
}

#[tokio::test]
async fn adding_a_skill_brings_its_missing_parents_first() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let uri = ana(&app, &store).await;
    let js = id(&store, "JavaScript");
    let parent = json!({"skillId": js, "level": 2, "years": 1});
    let body = json!({"skillId": id(&store, "Express.js"), "name": "Express.js", "level": 3, "years": 2, "parents": [parent]});
    let added = post(&app, &uri, body).await;
    assert_eq!(added.status, StatusCode::CREATED);
    let list = added.json();
    let languages = &list["groups"][0]["skills"];
    let javascript = languages
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == "JavaScript")
        .unwrap();
    assert_eq!(
        (&javascript["level"], &javascript["years"]),
        (&json!(2), &json!(1))
    );
    let frameworks = &groups(&list)[1].1;
    assert!(
        frameworks.contains(&"Node.js".to_owned()) && frameworks.contains(&"Express.js".to_owned())
    );
    let node = list["groups"][1]["skills"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == "Node.js")
        .unwrap();
    assert_eq!(
        (&node["level"], &node["years"]),
        (&json!(3), &json!(2)),
        "an unlisted parent takes the skill's values"
    );
    let again = post(
        &app,
        &uri,
        json!({"skillId": js, "name": "JavaScript", "level": 3, "years": 1}),
    )
    .await;
    assert_eq!(again.status, StatusCode::CONFLICT);
    assert_eq!(
        again.json()["error"],
        "JavaScript is already on your profile."
    );
}

#[tokio::test]
async fn a_custom_skill_is_created_once_and_named_skills_are_matched() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let uri = ana(&app, &store).await;
    let elixir = json!({"skillId": null, "name": " Zig ", "level": 1, "years": 0});
    let list = post(&app, &uri, elixir.clone()).await.json();
    assert_eq!(groups(&list)[2], ("custom".into(), vec!["Zig".into()]));
    assert_eq!(post(&app, &uri, elixir).await.status, StatusCode::CONFLICT);
    let named = json!({"skillId": null, "name": "docker", "level": 2, "years": 1});
    let list = post(&app, &uri, named).await.json();
    assert!(
        groups(&list)
            .iter()
            .any(|(_, names)| names.contains(&"Docker".to_owned()))
    );
}

#[tokio::test]
async fn invalid_unknown_and_foreign_requests_are_refused() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let uri = ana(&app, &store).await;
    let go = id(&store, "Golang");
    let bad = json!({"skillId": go, "name": "Golang", "level": 0, "years": 61, "parents": [{"skillId": go, "level": 9, "years": 1}]});
    let reply = post(&app, &uri, bad).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    let fields = reply.json()["fields"].clone();
    assert!(
        fields["level"].is_string()
            && fields["years"].is_string()
            && fields[format!("level:{go}")].is_string()
    );
    let blank = post(
        &app,
        &uri,
        json!({"skillId": null, "name": " ", "level": 1, "years": 0}),
    )
    .await;
    assert_eq!(blank.json()["fields"]["name"], "This field is required.");
    let unknown = json!({"skillId": Uuid::now_v7(), "name": "x", "level": 1, "years": 0});
    assert_eq!(
        post(&app, &uri, unknown).await.status,
        StatusCode::NOT_FOUND
    );
    let stranger = format!("/api/v1/users/{}/skills", Uuid::now_v7());
    assert_eq!(
        get(app.clone(), &stranger).await.status,
        StatusCode::NOT_FOUND
    );
    let body = json!({"skillId": go, "name": "Golang", "level": 1, "years": 0});
    assert_eq!(
        post(&app, &stranger, body).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        delete(&app, format!("{stranger}/{go}")).await.status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn levels_and_years_change_and_sorts_reorder_each_group() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let uri = ana(&app, &store).await;
    let go = json!({"skillId": id(&store, "Golang"), "name": "Golang", "level": 5, "years": 1});
    post(&app, &uri, go).await;
    let python = format!("{uri}/{}", id(&store, "Python"));
    let list = patch(&app, &python, json!({"level": 2, "years": 9}))
        .await
        .json();
    let row = |list: &Value| {
        list["groups"][0]["skills"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["name"] == "Python")
            .unwrap()
            .clone()
    };
    assert_eq!(
        (&row(&list)["level"], &row(&list)["years"]),
        (&json!(2), &json!(9))
    );
    let list = patch(&app, &python, json!({"level": 3})).await.json();
    assert_eq!(
        (&row(&list)["level"], &row(&list)["years"]),
        (&json!(3), &json!(9)),
        "years stay"
    );
    let languages = |sort: &str| {
        let app = app.clone();
        let uri = format!("{uri}?sort={sort}");
        async move { groups(&get(app, &uri).await.json())[0].1.clone() }
    };
    assert_eq!(languages("recent").await, ["Golang", "Python"]);
    assert_eq!(languages("years").await, ["Python", "Golang"]);
    assert_eq!(languages("level").await, ["Golang", "Python"]);
    assert_eq!(
        patch(&app, &python, json!({"level": 6})).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        patch(&app, &python, json!({"level": 1, "years": 61}))
            .await
            .status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let rust = format!("{uri}/{}", Uuid::now_v7());
    assert_eq!(
        patch(&app, &rust, json!({"level": 1})).await.status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn removing_a_parent_removes_what_builds_on_it() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let uri = ana(&app, &store).await;
    let list = delete(&app, format!("{uri}/{}", id(&store, "Python"))).await;
    assert_eq!(list.status, StatusCode::OK);
    assert_eq!(list.json()["groups"], json!([]));
    let again = delete(&app, format!("{uri}/{}", id(&store, "Python"))).await;
    assert_eq!(again.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = false)]
async fn postgres_adds_changes_and_removes_skills(pool: PgPool) {
    let app = pg_app(&pool).await;
    let store = Store::seeded();
    let uri = ana(&app, &store).await;
    let express =
        json!({"skillId": id(&store, "Express.js"), "name": "Express.js", "level": 3, "years": 2});
    let list = post(&app, &uri, express).await.json();
    assert_eq!(groups(&list)[0].1, ["JavaScript", "Python"]);
    let custom = json!({"skillId": null, "name": "Zig", "level": 1, "years": 0});
    assert_eq!(
        post(&app, &uri, custom.clone()).await.status,
        StatusCode::CREATED
    );
    assert_eq!(post(&app, &uri, custom).await.status, StatusCode::CONFLICT);
    let python = format!("{uri}/{}", id(&store, "Python"));
    let list = patch(&app, &python, json!({"level": 5})).await.json();
    assert_eq!(list["groups"][0]["skills"][1]["years"], 6);
    let missing = format!("{uri}/{}", id(&store, "Golang"));
    assert_eq!(
        patch(&app, &missing, json!({"level": 1})).await.status,
        StatusCode::NOT_FOUND
    );
    let list = delete(&app, format!("{uri}/{}", id(&store, "JavaScript")))
        .await
        .json();
    assert_eq!(groups(&list)[0].1, ["Python"]);
    assert_eq!(
        get(app, &format!("{uri}?sort=level")).await.json()["groups"][1]["skills"][0]["name"],
        "Django"
    );
}

/// Every row of the panel by name.
fn rows(list: &Value) -> Vec<Value> {
    let groups = list["groups"].as_array().unwrap();
    groups
        .iter()
        .flat_map(|g| g["skills"].as_array().unwrap().clone())
        .collect()
}

#[tokio::test]
async fn linked_skills_take_their_years_from_roles_and_projects() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let uri = ana(&app, &store).await;
    let user = uri.trim_end_matches("/skills");
    let link = |name: &str| json!({"skillId": id(&store, name), "name": name, "level": 4});
    let role = json!({"title": "Backend Engineer", "company": "Shopwave", "startYear": 2021,
        "endYear": null, "skills": [link("Django"), link("Git")], "projects": []});
    post(&app, format!("{user}/roles"), role).await;
    let project = json!({"name": "Old shop", "startYear": 2010, "endYear": 2012,
        "roleId": null, "skills": [link("Python"), link("Docker")]});
    post(&app, format!("{user}/projects"), project).await;
    let list = get(app.clone(), &format!("{uri}?sort=recent")).await.json();
    let all = rows(&list);
    let row = |name: &str| all.iter().find(|r| r["name"] == name).unwrap().clone();
    let python = row("Python");
    assert_eq!(
        (&python["years"], &python["detail"]),
        (&json!(7), &json!("7 years"))
    );
    assert_eq!(python["yearsEditable"], false);
    let tags: Vec<_> = python["usedIn"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["kind"].clone())
        .collect();
    assert_eq!(tags, [json!("role"), json!("project")]);
    assert_eq!(
        row("Django")["usedIn"][0]["label"],
        "Backend Engineer · Shopwave"
    );
    let names: Vec<_> = all.iter().map(|r| r["name"].clone()).collect();
    let at = |name: &str| names.iter().position(|n| n == name).unwrap();
    assert!(
        at("Git") < at("Docker"),
        "Git was used later, though Docker was added later"
    );
    let django = format!("{uri}/{}", id(&store, "Django"));
    let list = patch(&app, &django, json!({"level": 5, "years": 30}))
        .await
        .json();
    let django = rows(&list)
        .into_iter()
        .find(|r| r["name"] == "Django")
        .unwrap();
    assert_eq!(
        (&django["years"], &django["level"]),
        (&json!(5), &json!(5)),
        "derived years win"
    );
    let docker = format!("{uri}/{}", id(&store, "Docker"));
    let list = patch(&app, &docker, json!({"level": 3, "years": 30}))
        .await
        .json();
    let docker = rows(&list)
        .into_iter()
        .find(|r| r["name"] == "Docker")
        .unwrap();
    assert_eq!(docker["years"], 2, "a project gives Docker its years");
    let one = json!({"title": "QA Engineer", "startYear": 2026, "endYear": 2026,
        "skills": [link("Redis")], "projects": []});
    post(&app, format!("{user}/roles"), one).await;
    let list = get(app.clone(), &uri).await.json();
    let redis = rows(&list)
        .into_iter()
        .find(|r| r["name"] == "Redis")
        .unwrap();
    assert_eq!(redis["detail"], "1 year");
}
