//! What Mia made stays hers: Eve, signed in as herself, uses Mia's other ids, and both use a
//! custom skill of the same name.

use axum::Router;
use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::SESSIONS;
use crate::api::user_gap_item::{ana_elixir, gap, skill_id};
use crate::support::{delete, get, patch, pg_app, post, put};

/// The ids of the custom skill `name` on the profile of `user`, through their own search.
async fn found(app: &Router, user: &str, name: &str) -> Vec<Value> {
    let url = format!("{user}/skill-options?q={name}");
    let items = get(app.clone(), &url).await.json()["items"].clone();
    let known = |o: &&Value| o["skillId"].is_string();
    (items.as_array().unwrap().iter().filter(known))
        .map(|o| o["skillId"].clone())
        .collect()
}

/// Adds the custom skill `name` to the profile of `user`.
async fn add_custom(app: &Router, user: &str, name: &str) -> StatusCode {
    let body = json!({"name": name, "custom": true, "level": 3, "years": 1});
    post(app, format!("{user}/skills"), body).await.status
}

/// Eve: a second profile with the Elixir goal on the same app.
async fn eve(app: &Router) -> String {
    let created = post(app, "/api/v1/users", json!({"name": "Eve"})).await;
    let id = created.json()["userId"].as_str().unwrap().to_owned();
    let url = format!("/api/v1/users/{id}");
    let goal = json!({"type": "stack", "stackId": "elixir"});
    assert_eq!(post(app, format!("{url}/goals"), goal).await.status, 201);
    url
}

#[sqlx::test(migrations = false)]
async fn another_users_ids_do_nothing_under_your_own(pool: PgPool) {
    let (app, mia) = ana_elixir(&pool).await;
    let redis = skill_id(&pool, "Redis").await;
    let skills = json!([{"skillId": redis, "name": "Redis", "level": 2}]);
    let role = role_of(&skills);
    let mut project = role["projects"][0].clone();
    project["roleId"] = Value::Null;
    assert_eq!(
        post(&app, format!("{mia}/roles"), role.clone())
            .await
            .status,
        201
    );
    assert_eq!(
        post(&app, format!("{mia}/paths"), json!({})).await.status,
        201
    );
    let draft = post(
        &app,
        format!("{mia}/custom-skill-drafts"),
        json!({"name": "Oban", "note": "secret plans"}),
    )
    .await
    .json()["draftId"]
        .clone();
    let role_id: Uuid = one(&pool, "SELECT id FROM user_roles").await;
    let project_id: Uuid = one(&pool, "SELECT id FROM user_projects").await;
    let path_id: Uuid = one(&pool, "SELECT id FROM user_paths").await;
    let before = gap(&app, &mia).await;

    let eve = eve(&app).await;
    for (url, body) in [("roles", role), ("projects", project)] {
        let id = if url == "roles" { role_id } else { project_id };
        let item = format!("{eve}/{url}/{id}");
        assert_eq!(put(&app, &item, body).await.status, 404, "{item}");
        // A delete is idempotent, so it says "done" for any id; the counts below prove it did nothing.
        assert_eq!(delete(&app, &item).await.status, 204, "{item}");
    }
    // A role of her own that claims Mia's project gets a new one instead.
    let mut claim = role_of(&skills);
    claim["projects"][0]["id"] = json!(project_id);
    let claimed = post(&app, format!("{eve}/roles"), claim).await;
    assert_eq!(claimed.status, StatusCode::CREATED, "{}", claimed.text);
    let owner = "SELECT u.name FROM user_projects p JOIN users u ON u.id = p.user_id
                 ORDER BY p.id LIMIT 1";
    assert_eq!(
        one::<String>(&pool, owner).await,
        "Ana",
        "the first project"
    );
    let path = format!("{eve}/paths/{path_id}");
    for url in ["", "/badges", "/progress-reports"] {
        let reply = get(app.clone(), &format!("{path}{url}")).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{url}");
    }
    let seen = patch(&app, &path, json!({"isChangeSeen": true})).await;
    assert_eq!(seen.status, StatusCode::NOT_FOUND);
    let add = json!({"name": "Oban", "custom": true, "draftId": draft});
    let stolen = post(&app, format!("{eve}/gap-items"), add).await;
    assert_eq!(stolen.status, StatusCode::NOT_FOUND, "{:?}", stolen.json());

    assert_eq!(gap(&app, &mia).await, before);
    let roles = get(app.clone(), &format!("{mia}/roles")).await.json();
    let kept = &roles["items"][0];
    assert_eq!(kept["id"], json!(role_id));
    assert_eq!(kept["projects"][0]["id"], json!(project_id));
    assert_eq!(kept["projects"][0]["name"], "Shop");
}

/// A role with one project, both linked to `skills`.
fn role_of(skills: &Value) -> Value {
    json!({"title": "Backend Engineer", "company": "", "startYear": 2021, "endYear": null,
           "skills": skills, "projects": [{"name": "Shop", "summary": "", "startYear": 2022,
                                           "endYear": 2024, "skills": skills}]})
}

/// The one value `sql` selects.
async fn one<T>(pool: &PgPool, sql: &'static str) -> T
where
    T: Send + Unpin + sqlx::Type<sqlx::Postgres> + for<'r> sqlx::Decode<'r, sqlx::Postgres>,
{
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrations = false)]
async fn a_custom_skill_is_its_creators_alone(pool: PgPool) {
    let app = pg_app(&pool).await;
    let (mia, eve) = (eve(&app).await, eve(&app).await);
    assert_eq!(add_custom(&app, &mia, "Nerves").await, StatusCode::CREATED);
    assert!(found(&app, &eve, "Nerves").await.is_empty(), "never shown");
    let public = get(app.clone(), "/api/v1/skills?q=Nerves").await.json();
    assert!(!public.to_string().contains("\"skillId\":\""), "{public}");
    // The same name is Eve's own skill, with its own notes; Mia's id is unknown to her.
    let hers: Uuid = one(&pool, "SELECT id FROM skills WHERE source = 'custom'").await;
    let by_id = json!({"skillId": hers, "name": "Nerves", "level": 3, "years": 1});
    let reply = post(&app, format!("{eve}/skills"), by_id).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    for name in ["nerves", "NERVES"] {
        let status = add_custom(&app, &eve, name).await;
        assert!(status == 201 || status == 409, "{status}");
    }
    let customs = "SELECT count(*) FROM skills WHERE source = 'custom'";
    assert_eq!(one::<i64>(&pool, customs).await, 2, "one each");
    // A graph skill's name never becomes a custom one.
    add_custom(&app, &eve, "redis").await;
    assert_eq!(one::<i64>(&pool, customs).await, 2);
    // Deleting Mia takes her skill and leaves Eve's.
    let id: Uuid = mia.rsplit('/').next().unwrap().parse().unwrap();
    let gone = sqlx::query("DELETE FROM users WHERE id = $1").bind(id);
    gone.execute(&pool).await.unwrap();
    let skills = get(app, &format!("{eve}/skills")).await.json().to_string();
    assert!(skills.contains("nerves"), "{skills}");
    assert_eq!(one::<i64>(&pool, customs).await, 1);
}

#[sqlx::test(migrations = false)]
async fn resetting_the_demo_leaves_everyone_elses_skills(pool: PgPool) {
    let app = pg_app(&pool).await;
    let demo = post(&app, SESSIONS, json!({"demo": true})).await.json();
    let ana = format!("/api/v1/users/{}", demo["user"]["userId"].as_str().unwrap());
    assert_eq!(add_custom(&app, &ana, "Oban").await, StatusCode::CREATED);
    let mia = eve(&app).await;
    assert_eq!(
        add_custom(&app, &mia, "Broadway").await,
        StatusCode::CREATED
    );
    let item = json!({"name": "Oban", "custom": true});
    assert_eq!(
        post(&app, format!("{mia}/gap-items"), item).await.status,
        201
    );
    assert_eq!(
        post(&app, format!("{mia}/paths"), json!({})).await.status,
        201
    );
    let again = post(&app, SESSIONS, json!({"demo": true})).await;
    assert_eq!(again.status, StatusCode::CREATED);
    // The demo was opened in Mia's browser, so she signs back in.
    let id = mia.rsplit('/').next().unwrap();
    post(&app, SESSIONS, json!({ "userId": id })).await;
    let skills = get(app, &format!("{mia}/skills")).await.json().to_string();
    assert!(skills.contains("Broadway"), "{skills}");
    let steps = "SELECT count(*) FROM user_path_steps p JOIN skills s ON s.id = p.skill_id
                 JOIN user_paths u ON u.id = p.user_path_id JOIN users o ON o.id = u.user_id
                 WHERE s.name = 'Oban' AND o.name = 'Eve'";
    assert_eq!(
        one::<i64>(&pool, steps).await,
        1,
        "still a step of the path"
    );
}
