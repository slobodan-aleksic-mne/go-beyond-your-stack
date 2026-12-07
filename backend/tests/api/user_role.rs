//! Routes 27–30, `/api/v1/users/{user_id}/roles`: a role with its skill links and projects is
//! saved in one write, and its skills join the profile (never lowering a level or years).

use axum::{Router, http::StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::ana::{ana_draft, new_user};
use crate::support::in_memory::Store;
use crate::support::{delete, get, memory_app, pg_app, post, put};

/// Ana (Python 4 · 6 y, Django 4 · 5 y); returns her URL.
async fn ana(app: &Router, store: &Store) -> String {
    let user = post(app, "/api/v1/users", ana_draft(store)).await.json();
    format!("/api/v1/users/{}", user["userId"].as_str().unwrap())
}

/// A link to the named skill.
fn link(store: &Store, name: &str, level: u8) -> Value {
    let id = store.lock().skill_named(name).0;
    json!({"skillId": id, "name": name, "level": level})
}

/// Backend Engineer at Shopwave since 2021 with `FastAPI`, and one project from 2022 to 2024.
fn role(store: &Store) -> Value {
    json!({
        "title": " backend engineer", "company": "Shopwave", "startYear": 2021, "endYear": null,
        "skills": [link(store, "FastAPI", 5)],
        "projects": [{"name": "Checkout", "summary": "Payments", "startYear": 2022,
                      "endYear": 2024, "skills": [link(store, "Redis", 2)]}]
    })
}

/// (name, level, years) of each profile skill.
async fn profile(app: &Router, user: &str) -> Vec<(String, u64, u64)> {
    let list = get(app.clone(), &format!("{user}/skills")).await.json();
    let mut rows = Vec::new();
    for group in list["groups"].as_array().unwrap() {
        for s in group["skills"].as_array().unwrap() {
            let name = s["name"].as_str().unwrap().to_owned();
            rows.push((
                name,
                s["level"].as_u64().unwrap(),
                s["years"].as_u64().unwrap(),
            ));
        }
    }
    rows.sort();
    rows
}

#[tokio::test]
async fn a_role_saves_its_projects_and_raises_the_profile() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let user = ana(&app, &store).await;
    let created = post(&app, format!("{user}/roles"), role(&store)).await;
    assert_eq!(created.status, StatusCode::CREATED);
    assert_eq!(
        created.json()["message"],
        "Backend Engineer added · 2 skills added to your profile, 1 updated"
    );
    let skills = profile(&app, &user).await;
    assert!(skills.contains(&("FastAPI".into(), 5, 5)), "{skills:?}");
    assert!(
        skills.contains(&("Python".into(), 5, 5)),
        "the role gives its years"
    );
    assert!(skills.contains(&("Redis".into(), 2, 2)));
    let roles = get(app.clone(), &format!("{user}/roles")).await.json();
    let first = &roles["items"][0];
    assert_eq!(
        (&first["title"], &first["period"]),
        (&json!("Backend Engineer"), &json!("2021–Present"))
    );
    assert_eq!(
        (&first["current"], &roles["importNote"]),
        (&json!(true), &Value::Null)
    );
    let names: Vec<_> = first["skills"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["name"].clone(), s["depth"].clone()))
        .collect();
    assert_eq!(
        names,
        [(json!("Python"), json!(0)), (json!("FastAPI"), json!(1))]
    );
    assert_eq!(first["skills"][0]["level"], 5);
    assert_eq!(first["skills"][0]["onProfile"], true);
    assert_eq!(first["projects"][0]["name"], "Checkout");
    assert_eq!(first["projects"][0]["skills"][0]["name"], "Redis");
    let again = post(&app, format!("{user}/roles"), role(&store))
        .await
        .json();
    assert_eq!(again["message"], "Backend Engineer added");
}

#[tokio::test]
async fn invalid_roles_name_each_field() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let user = ana(&app, &store).await;
    let mut bad = role(&store);
    bad["title"] = json!("Backend Engineer, Go");
    bad["company"] = json!("x".repeat(81));
    bad["skills"][0]["level"] = json!(6);
    bad["projects"][0]["startYear"] = json!(2019);
    bad["projects"][0]["skills"] = json!([{"skillId": "custom-1", "name": " ", "level": 2}]);
    let reply = post(&app, format!("{user}/roles"), bad).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    let fields = &reply.json()["fields"];
    assert_eq!(fields["title"], "Pick a job title from the list.");
    assert_eq!(fields["company"], "Keep it under 80 characters.");
    assert_eq!(fields["skills"], "Pick a level from 1 to 5 for each skill.");
    assert_eq!(
        fields["projects.0.startYear"],
        "Enter a year from 2021 to 2026 (the role's years)."
    );
    assert_eq!(fields["projects.0.skills"], "This field is required.");
    let mut many = role(&store);
    many["startYear"] = json!(2030);
    many["projects"] = json!(vec![role(&store)["projects"][0].clone(); 11]);
    let fields = post(&app, format!("{user}/roles"), many).await.json()["fields"].clone();
    assert_eq!(fields["projects"], "Add at most 10 projects per role.");
    assert_eq!(fields["startYear"], "Enter a year from 1970 to 2026.");
    assert_eq!(
        fields["projects.0.startYear"],
        Value::Null,
        "checked against 1970–2026 only"
    );
}

#[tokio::test]
async fn unknown_users_skills_and_roles_are_404() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let nobody = format!("/api/v1/users/{}", Uuid::now_v7());
    assert_eq!(
        get(app.clone(), &format!("{nobody}/roles")).await.status,
        StatusCode::NOT_FOUND
    );
    let reply = post(&app, format!("{nobody}/roles"), role(&store)).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    let gone = delete(&app, format!("{nobody}/roles/{}", Uuid::now_v7())).await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);
    let user = ana(&app, &store).await;
    let mut unknown = role(&store);
    unknown["skills"] = json!([{"skillId": Uuid::now_v7(), "name": "Nope", "level": 1}]);
    let reply = post(&app, format!("{user}/roles"), unknown).await;
    assert_eq!(reply.json()["error"], "This skill does not exist.");
    let missing = put(
        &app,
        format!("{user}/roles/{}", Uuid::now_v7()),
        role(&store),
    )
    .await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    let fresh = new_user(&app, "Bo").await;
    assert_eq!(
        get(app, &format!("{fresh}/roles")).await.json()["items"],
        json!([])
    );
}

/// Saves the role, then reads the roles back.
async fn saved_roles(app: &Router, user: &str, body: Value) -> Value {
    let reply = post(app, format!("{user}/roles"), body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.text);
    get(app.clone(), &format!("{user}/roles")).await.json()
}

#[tokio::test]
async fn an_update_edits_adds_and_removes_projects_and_custom_links_are_created() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let user = ana(&app, &store).await;
    let mut old = role(&store);
    old["title"] = json!("QA Engineer");
    old["company"] = json!("");
    (old["startYear"], old["endYear"]) = (json!(2015), json!(2018));
    old["projects"] = json!([]);
    saved_roles(&app, &user, old).await;
    let roles = saved_roles(&app, &user, role(&store)).await;
    let titles: Vec<_> = roles["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["title"].clone())
        .collect();
    assert_eq!(
        titles,
        [json!("Backend Engineer"), json!("QA Engineer")],
        "current first"
    );
    let current = &roles["items"][0];
    let kept = current["projects"][0]["id"].clone();
    let mut edit = role(&store);
    edit["projects"][0]["id"] = kept.clone();
    edit["projects"][0]["name"] = json!("Checkout v2");
    let side = json!({"name": "Search", "startYear": 2023, "endYear": 2023,
                      "skills": [{"skillId": "custom-1", "name": "Meilisearch", "level": 3}]});
    edit["projects"].as_array_mut().unwrap().push(side);
    let uri = format!("{user}/roles/{}", current["id"].as_str().unwrap());
    let saved = put(&app, &uri, edit).await;
    assert_eq!(
        saved.json()["message"],
        "Backend Engineer saved · 1 skill added to your profile"
    );
    let roles = get(app.clone(), &format!("{user}/roles")).await.json();
    let projects = &roles["items"][0]["projects"];
    assert_eq!(
        (&projects[0]["id"], &projects[0]["name"]),
        (&kept, &json!("Checkout v2"))
    );
    assert_eq!(projects[1]["skills"][0]["name"], "Meilisearch");
    let mut fewer = role(&store);
    fewer["projects"] = json!([]);
    put(&app, &uri, fewer).await;
    let roles = get(app.clone(), &format!("{user}/roles")).await.json();
    assert_eq!(roles["items"][0]["projects"], json!([]));
    let old = &roles["items"][1];
    assert_eq!(
        (&old["period"], &old["current"]),
        (&json!("2015–2018"), &json!(false))
    );
}

#[tokio::test]
async fn deleting_a_role_keeps_its_projects_as_side_projects() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let user = ana(&app, &store).await;
    let roles = saved_roles(&app, &user, role(&store)).await;
    let uri = format!("{user}/roles/{}", roles["items"][0]["id"].as_str().unwrap());
    assert_eq!(delete(&app, &uri).await.status, StatusCode::NO_CONTENT);
    assert_eq!(
        delete(&app, &uri).await.status,
        StatusCode::NO_CONTENT,
        "idempotent"
    );
    let projects = get(app.clone(), &format!("{user}/projects")).await.json();
    assert_eq!(projects["items"][0]["roleId"], Value::Null);
    assert_eq!(projects["items"][0]["context"], Value::Null);
}

#[sqlx::test(migrations = false)]
async fn postgres_saves_updates_and_deletes_roles(pool: PgPool) {
    let app = pg_app(&pool).await;
    let store = Store::seeded();
    let user = ana(&app, &store).await;
    let created = post(&app, format!("{user}/roles"), role(&store))
        .await
        .json();
    assert_eq!(
        created["message"],
        "Backend Engineer added · 2 skills added to your profile, 1 updated"
    );
    assert!(
        profile(&app, &user)
            .await
            .contains(&("FastAPI".into(), 5, 5))
    );
    let roles = get(app.clone(), &format!("{user}/roles")).await.json();
    let current = &roles["items"][0];
    let uri = format!("{user}/roles/{}", current["id"].as_str().unwrap());
    let mut edit = role(&store);
    edit["endYear"] = json!(2025);
    edit["projects"][0]["id"] = current["projects"][0]["id"].clone();
    edit["projects"][0]["name"] = json!("Checkout v2");
    edit["projects"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name": "Search", "startYear": 2023,
        "endYear": null, "skills": []}));
    let saved = put(&app, &uri, edit).await;
    assert_eq!(
        saved.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "an ongoing project in a role that ended"
    );
    let mut edit = role(&store);
    edit["projects"][0]["id"] = current["projects"][0]["id"].clone();
    edit["projects"][0]["name"] = json!("Checkout v2");
    assert_eq!(
        put(&app, &uri, edit).await.json()["message"],
        "Backend Engineer saved"
    );
    let roles = get(app.clone(), &format!("{user}/roles")).await.json();
    assert_eq!(roles["items"][0]["projects"][0]["name"], "Checkout v2");
    assert_eq!(
        roles["items"][0]["projects"][0]["id"],
        current["projects"][0]["id"]
    );
    let mut other = role(&store);
    other["projects"][0]["id"] = current["projects"][0]["id"].clone();
    let other = post(&app, format!("{user}/roles"), other).await;
    assert_eq!(other.status, StatusCode::CREATED);
    let roles = get(app.clone(), &format!("{user}/roles")).await.json();
    let first_project = |i: usize| roles["items"][i]["projects"][0]["id"].clone();
    assert_ne!(
        first_project(0),
        first_project(1),
        "the new role got its own project"
    );
    let gone = put(
        &app,
        format!("{user}/roles/{}", Uuid::now_v7()),
        role(&store),
    )
    .await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);
    assert_eq!(delete(&app, &uri).await.status, StatusCode::NO_CONTENT);
    let projects = get(app.clone(), &format!("{user}/projects")).await.json();
    assert_eq!(projects["items"][0]["roleId"], Value::Null);
    let left = get(app, &format!("{user}/roles")).await.json();
    assert_eq!(
        left["items"].as_array().unwrap().len(),
        1,
        "only the other role is left"
    );
}

#[tokio::test]
async fn a_role_never_takes_over_another_roles_project() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let user = ana(&app, &store).await;
    let created = post(&app, format!("{user}/roles"), role(&store)).await;
    let location = created.headers["location"].to_str().unwrap().to_owned();
    assert!(
        location.starts_with(&format!("{user}/roles/")),
        "{location}"
    );
    let mut other = role(&store);
    other["title"] = json!("QA Engineer");
    other["startYear"] = json!(2022);
    let roles = saved_roles(&app, &user, other).await;
    let theirs = roles["items"][1]["projects"][0]["id"].clone();
    let mut steal = role(&store);
    steal["title"] = json!("QA Engineer");
    steal["startYear"] = json!(2022);
    steal["projects"][0]["id"] = theirs.clone();
    steal["projects"][0]["name"] = json!("Mine now");
    let qa = roles["items"][0]["id"].as_str().unwrap();
    assert_eq!(roles["items"][0]["title"], "QA Engineer");
    put(&app, format!("{user}/roles/{qa}"), steal).await;
    let roles = get(app.clone(), &format!("{user}/roles")).await.json();
    let backend = &roles["items"][1]["projects"][0];
    assert_eq!(
        (&backend["id"], &backend["name"]),
        (&theirs, &json!("Checkout"))
    );
    let names: Vec<_> = roles["items"][0]["projects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].clone())
        .collect();
    assert_eq!(
        names,
        [json!("Mine now")],
        "a new project, the old one replaced"
    );
    assert_ne!(roles["items"][0]["projects"][0]["id"], theirs);
}

#[tokio::test]
async fn an_unknown_skill_leaves_no_custom_skill_behind() {
    let store = Store::seeded();
    let app = memory_app(&store);
    let user = ana(&app, &store).await;
    let mut body = role(&store);
    body["skills"] = json!([{"skillId": "custom-1", "name": "Zzz tool", "level": 2},
                            {"skillId": Uuid::now_v7(), "name": "Nope", "level": 2}]);
    let reply = post(&app, format!("{user}/roles"), body).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert!(!store.lock().skills.iter().any(|s| s.name == "Zzz tool"));
}
