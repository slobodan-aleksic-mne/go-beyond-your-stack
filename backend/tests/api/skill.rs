//! Route 2, `GET /api/v1/skills`: the one skill search behind every dropdown.

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::in_memory::Store;
use crate::support::{get, memory_app, pg_app};

fn names(page: &Value) -> Vec<String> {
    let items = page["items"].as_array().unwrap();
    items
        .iter()
        .map(|i| i["name"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn hits_show_their_chain_and_the_parents_they_bring() {
    let page = get(memory_app(&Store::seeded()), "/api/v1/skills?q=angu")
        .await
        .json();
    assert_eq!(page["total"], 2, "Angular, then \"angu\" as a custom skill");
    let angular = &page["items"][0];
    assert_eq!(angular["chain"], "JavaScript / TypeScript / Angular");
    let parents: Vec<_> = angular["parents"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].clone())
        .collect();
    assert_eq!(parents, [json!("JavaScript"), json!("TypeScript")]);
    assert_eq!(
        (&angular["category"], &angular["custom"]),
        (&json!("Framework"), &json!(false))
    );
}

#[tokio::test]
async fn excluded_skills_are_left_out_and_count_as_held() {
    let store = Store::seeded();
    let (python, django) = {
        let tables = store.lock();
        (
            tables.skill_named("Python").0,
            tables.skill_named("Django").0,
        )
    };
    let uri = format!("/api/v1/skills?q=d&exclude={django},nope,{python}");
    let page = get(memory_app(&store), &uri).await.json();
    assert!(!names(&page).contains(&"Django".to_owned()));
    let flask = format!("/api/v1/skills?q=flask&exclude={python}");
    let flask = get(memory_app(&store), &flask).await.json();
    assert_eq!(flask["items"][0]["parents"], json!([]));
}

#[tokio::test]
async fn unknown_text_is_offered_as_custom_and_empty_text_finds_nothing() {
    let app = memory_app(&Store::seeded());
    let page = get(app.clone(), "/api/v1/skills?q=Elixir").await.json();
    let custom = &page["items"][0];
    assert_eq!(
        (&custom["skillId"], &custom["custom"]),
        (&Value::Null, &json!(true))
    );
    assert_eq!(
        (&custom["name"], &custom["category"]),
        (&json!("Elixir"), &json!("Custom"))
    );
    let empty = get(app.clone(), "/api/v1/skills").await.json();
    assert_eq!(empty, json!({"items": [], "nextCursor": null, "total": 0}));
    let paged = get(app.clone(), "/api/v1/skills?q=a&limit=2").await.json();
    assert_eq!(paged["nextCursor"], "2");
    let bad = get(app, "/api/v1/skills?q=a&limit=51").await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = false)]
async fn postgres_searches_the_seeded_graph(pool: PgPool) {
    let app = pg_app(&pool).await;
    let page = get(app, "/api/v1/skills?q=django").await.json();
    assert_eq!(page["items"][0]["chain"], "Python / Django");
    assert_eq!(page["items"][0]["parents"][0]["name"], "Python");
    assert_eq!(page["items"][0]["parents"][0]["category"], "Language");
}
