//! Routes 40–43, `/api/v1/users/{user_id}/gap-items`: the gap of the current goal and its edits.

mod review;

use axum::Router;
use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use backend::domain::{SkillId, UserId};
use backend::ports::SkillCompletionRepository;
use backend::repositories::postgres::PgSkillCompletionRepository;

use crate::support::ana::{ana_draft, new_user};
use crate::support::in_memory::Store;
use crate::support::{delete, get, patch, pg_app, post};

/// Ana (Python / Django) on Postgres with the Elixir / Phoenix goal; returns the app and her URL.
pub async fn ana_elixir(pool: &PgPool) -> (Router, String) {
    ana_elixir_on(pg_app(pool).await).await
}

/// Ana on `app`, with the stack goal Elixir.
pub async fn ana_elixir_on(app: Router) -> (Router, String) {
    let user = post(&app, "/api/v1/users", ana_draft(&Store::seeded()))
        .await
        .json();
    let url = format!("/api/v1/users/{}", user["userId"].as_str().unwrap());
    post(
        &app,
        format!("{url}/goals"),
        json!({"type": "stack", "stackId": "elixir"}),
    )
    .await;
    (app, url)
}

/// The gap view.
pub async fn gap(app: &Router, user: &str) -> Value {
    get(app.clone(), &format!("{user}/gap-items")).await.json()
}

/// The skill ids of the gap's cards, in order.
pub fn card_ids(view: &Value) -> Vec<String> {
    view["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|g| g["cards"].as_array().unwrap().iter())
        .map(|c| c["skillId"].as_str().unwrap().to_owned())
        .collect()
}

/// The id of the graph skill `name`.
pub async fn skill_id(pool: &PgPool, name: &str) -> String {
    let id: Uuid = sqlx::query_scalar("SELECT id FROM skills WHERE name = $1 AND source = 'graph'")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap();
    id.to_string()
}

/// Marks `skill` reached at level 5 for the user at `url`.
pub async fn finish_step(pool: &PgPool, url: &str, skill: &str) {
    let user = UserId(url.rsplit('/').next().unwrap().parse().unwrap());
    PgSkillCompletionRepository::new(pool.clone())
        .complete(user, SkillId(skill.parse().unwrap()), 5, None)
        .await
        .unwrap();
}

#[sqlx::test(migrations = false)]
async fn no_goal_is_the_empty_gap_and_an_unknown_user_is_404(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = post(&app, "/api/v1/users", ana_draft(&Store::seeded()))
        .await
        .json();
    let url = format!("/api/v1/users/{}", user["userId"].as_str().unwrap());
    assert_eq!(gap(&app, &url).await["mode"], "empty");
    let nobody = format!("/api/v1/users/{}", Uuid::nil());
    let reply = get(app.clone(), &format!("{nobody}/gap-items")).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    let reply = post(&app, format!("{url}/gap-items"), json!({"name": "Zig"})).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = false)]
async fn the_unbuilt_gap_lists_the_plan_and_is_editable(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let view = gap(&app, &user).await;
    assert_eq!(view["mode"], "stack");
    assert_eq!(view["editable"], true);
    assert_eq!(view["action"], "generate");
    assert_eq!(view["lockNote"], Value::Null);
    assert_eq!(card_ids(&view).len(), 8);
    assert_eq!(view["startHere"]["name"], "Elixir syntax");
    assert_ne!(view["addable"], json!([]));
}

#[sqlx::test(migrations = false)]
async fn removing_and_adding_back_restores_a_plan_skill(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let before = card_ids(&gap(&app, &user).await);
    let pubsub = &before[5];
    let reply = delete(&app, format!("{user}/gap-items/{pubsub}")).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert!(
        reply.json()["message"]
            .as_str()
            .unwrap()
            .contains("removed")
    );
    assert!(!card_ids(&gap(&app, &user).await).contains(pubsub));
    let reply = delete(&app, format!("{user}/gap-items/{pubsub}")).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    let reply = post(
        &app,
        format!("{user}/gap-items"),
        json!({"skillId": pubsub}),
    )
    .await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(card_ids(&gap(&app, &user).await), before);
}

#[sqlx::test(migrations = false)]
async fn a_graph_skill_comes_with_its_missing_parents(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let before = card_names(&gap(&app, &user).await);
    let k8s = skill_id(&pool, "Kubernetes").await;
    let reply = post(&app, format!("{user}/gap-items"), json!({"skillId": k8s})).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    let after = card_ids(&gap(&app, &user).await);
    assert!(after.contains(&k8s));
    let names = card_names(&gap(&app, &user).await);
    let added: Vec<_> = names.iter().filter(|n| !before.contains(n)).collect();
    assert_eq!(added.len(), 1, "its group DevOps is no step: {added:?}");
    let again = post(&app, format!("{user}/gap-items"), json!({"skillId": k8s})).await;
    assert_eq!(again.status, StatusCode::CONFLICT);
    let unknown = json!({"skillId": Uuid::nil().to_string()});
    let reply = post(&app, format!("{user}/gap-items"), unknown).await;
    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    let bad = post(
        &app,
        format!("{user}/gap-items"),
        json!({"skillId": "nope"}),
    )
    .await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = false)]
async fn a_custom_skill_is_created_once_and_named_by_the_user(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let body = json!({"name": "  Nerves firmware ", "custom": true});
    let reply = post(&app, format!("{user}/gap-items"), body).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    let view = gap(&app, &user).await;
    assert!(view.to_string().contains("Nerves firmware"));
    let again = json!({"name": "Nerves firmware", "custom": true});
    let reply = post(&app, format!("{user}/gap-items"), again).await;
    assert_eq!(reply.status, StatusCode::CONFLICT);
    let blank = post(&app, format!("{user}/gap-items"), json!({"name": " "})).await;
    assert_eq!(blank.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = false)]
async fn review_decisions_approve_adds_and_anything_else_is_422(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let k8s = skill_id(&pool, "Kubernetes").await;
    let url = format!("{user}/gap-items/{k8s}");
    let reply = patch(&app, url.clone(), json!({"status": "rejected"})).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    let reply = patch(&app, url, json!({"status": "approved"})).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert!(card_ids(&gap(&app, &user).await).contains(&k8s));
}

#[sqlx::test(migrations = false)]
async fn the_last_skill_cannot_be_removed(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let ids = card_ids(&gap(&app, &user).await);
    let (last, rest) = ids.split_last().unwrap();
    for id in rest {
        let reply = delete(&app, format!("{user}/gap-items/{id}")).await;
        assert_eq!(reply.status, StatusCode::OK, "{id}");
    }
    let reply = delete(&app, format!("{user}/gap-items/{last}")).await;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrations = false)]
async fn on_a_built_path_edits_save_versions_and_finished_steps_stay(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let ids = card_ids(&gap(&app, &user).await);
    let reply = post(&app, format!("{user}/paths"), json!({})).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    finish_step(&pool, &user, &ids[0]).await;
    let reply = delete(&app, format!("{user}/gap-items/{}", ids[0])).await;
    assert_eq!(reply.status, StatusCode::CONFLICT);
    let reply = delete(&app, format!("{user}/gap-items/{}", ids[5])).await;
    assert_eq!(reply.status, StatusCode::OK);
    let message = reply.json()["message"].as_str().unwrap().to_owned();
    assert!(message.contains("path version 2"), "{message}");
    let view = gap(&app, &user).await;
    assert_eq!(view["action"], "continue");
    let paths = get(app.clone(), &format!("{user}/paths")).await.json();
    assert_eq!(paths["items"].as_array().unwrap().len(), 2);
    assert_eq!(paths["items"][1]["isActive"], true);
}

/// Jo (JavaScript / Node.js, plus React.js) with the JavaScript / TypeScript / Angular goal.
async fn jo_angular(pool: &PgPool) -> (Router, String) {
    let app = pg_app(pool).await;
    let mut skills = Vec::new();
    for (name, level, years) in [("JavaScript", 4, 6), ("Node.js", 3, 4), ("React.js", 3, 3)] {
        let id = skill_id(pool, name).await;
        skills.push(json!({"skillId": id, "name": name, "level": level, "years": years}));
    }
    let draft = json!({"name": "Jo", "homeStack": "JavaScript / Node.js", "skills": skills,
        "goal": null, "confirmed": []});
    let user = post(&app, "/api/v1/users", draft).await.json();
    let url = format!("/api/v1/users/{}", user["userId"].as_str().unwrap());
    let goal = json!({"type": "stack", "stackId": "g-javascript-typescript-angular"});
    post(&app, format!("{url}/goals"), goal).await;
    (app, url)
}

/// The tree's nodes as (name, column, state).
fn nodes(view: &Value) -> Vec<(String, u64, String)> {
    let list = view["tree"]["nodes"].as_array().unwrap();
    list.iter()
        .map(|n| {
            let name = n["name"].as_str().unwrap().to_owned();
            (
                name,
                n["column"].as_u64().unwrap(),
                n["state"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[sqlx::test(migrations = false)]
async fn a_graph_chain_tree_splits_language_and_frameworks(pool: PgPool) {
    let (app, user) = jo_angular(&pool).await;
    let view = gap(&app, &user).await;
    let columns: Vec<&str> = (view["tree"]["columns"].as_array().unwrap().iter())
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert_eq!(columns, ["language", "tools", "tier1", "tier2", "goal"]);
    let nodes = nodes(&view);
    assert_eq!(nodes[0], ("JavaScript".into(), 0, "have".into()));
    assert_eq!(nodes[1], ("Node.js".into(), 1, "have".into()));
    assert!(nodes.contains(&("TypeScript".into(), 3, "locked".into())));
    assert!(nodes.iter().any(|n| n.2 == "ready"));
    let path = post(&app, format!("{user}/paths"), json!({})).await.json();
    assert_eq!(path["timeline"][0]["state"], "known");
    assert_eq!(path["timeline"][0]["name"], "JavaScript");
    let last = path["timeline"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(last["name"], "Build an Angular app");
}

#[sqlx::test(migrations = false)]
async fn without_a_home_stack_the_tree_starts_at_tier_one(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = new_user(&app, "Sam").await;
    post(
        &app,
        format!("{user}/goals"),
        json!({"type": "stack", "stackId": "elixir"}),
    )
    .await;
    let view = gap(&app, &user).await;
    let columns: Vec<&str> = (view["tree"]["columns"].as_array().unwrap().iter())
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert_eq!(columns, ["tier1", "tier2", "goal"]);
    assert!(nodes(&view).iter().all(|n| n.2 != "have"));
}

#[sqlx::test(migrations = false)]
async fn role_and_project_goals_label_their_gap(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let role = json!({"type": "role", "roleId": "Backend Engineer", "stackId": "rust"});
    post(&app, format!("{user}/goals"), role).await;
    let quest = gap(&app, &user).await["quest"].clone();
    assert_eq!(
        quest["title"],
        "Python / Django → Backend Engineer · Rust / Axum"
    );
    assert_eq!(quest["goalLabel"], "Role · Backend Engineer · Rust / Axum");
    let project = json!({"type": "project", "description": "A live chat"});
    post(&app, format!("{user}/goals"), project).await;
    let quest = gap(&app, &user).await["quest"].clone();
    assert_eq!(quest["title"], "Project: A live chat");
    assert_eq!(quest["goalLabel"], "Project · A live chat");
    let long = json!({"type": "project", "description": "Chat ".repeat(20)});
    post(&app, format!("{user}/goals"), long).await;
    let title = gap(&app, &user).await["quest"]["title"].clone();
    assert_eq!(
        title.as_str().unwrap().chars().count(),
        "Project: ".len() + 70
    );
}

/// The names on the gap's cards.
fn card_names(view: &Value) -> Vec<String> {
    (view["groups"].as_array().unwrap().iter())
        .flat_map(|g| g["cards"].as_array().unwrap())
        .map(|c| c["name"].as_str().unwrap().to_owned())
        .collect()
}

#[sqlx::test(migrations = false)]
async fn each_role_adds_its_own_skills_to_the_same_stack(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let stack = card_names(&gap(&app, &user).await);
    let mut added = Vec::new();
    for role in ["Backend Engineer", "Frontend Engineer"] {
        let goal = json!({"type": "role", "roleId": role, "stackId": "elixir"});
        post(&app, format!("{user}/goals"), goal).await;
        let names = card_names(&gap(&app, &user).await);
        assert!(stack.iter().all(|n| names.contains(n)), "{role}");
        added.push(names.into_iter().filter(|n| !stack.contains(n)));
    }
    let added: Vec<Vec<String>> = added.into_iter().map(Iterator::collect).collect();
    let list = gap(&app, &user).await["missing"].clone();
    assert_eq!(
        list["title"],
        "12 skills missing for Frontend Engineer · Elixir / Phoenix"
    );
    let first = &list["items"][0];
    assert_eq!(
        (&first["rank"], &first["hours"]),
        (&json!(1), &json!("12 h"))
    );
    assert_eq!(first["origin"], "Elixir / Phoenix");
    assert_eq!(list["items"][11]["origin"], "Frontend Engineer");
    assert_eq!(list["items"][11]["level"], "New → Lv 3");
    assert_eq!(added[0], ["REST API", "SQL", "Docker"]);
    assert_eq!(added[1], ["JavaScript", "HTML", "CSS", "React.js"]);
    // A role skill is an ordinary gap skill: it can be removed, and the path is built without it.
    let css = skill_id(&pool, "CSS").await;
    let gone = delete(&app, format!("{user}/gap-items/{css}")).await;
    assert!(gone.status.is_success(), "{:?}", gone.json());
    let path = post(&app, format!("{user}/paths"), json!({})).await;
    assert_eq!(path.status, StatusCode::CREATED);
    let names = card_names(&gap(&app, &user).await);
    assert!(names.contains(&"React.js".to_owned()) && !names.contains(&"CSS".to_owned()));
}

#[sqlx::test(migrations = false)]
async fn known_plan_skills_and_tools_stand_on_the_left(pool: PgPool) {
    let app = pg_app(&pool).await;
    let mut skills = Vec::new();
    for (name, level, years) in [
        ("JavaScript", 4, 6),
        ("TypeScript", 3, 2),
        ("React.js", 3, 3),
        ("Node.js", 2, 1),
    ] {
        let id = skill_id(&pool, name).await;
        skills.push(json!({"skillId": id, "name": name, "level": level, "years": years}));
    }
    let draft = json!({"name": "Lee", "skills": skills,
        "goal": null, "confirmed": []});
    let user = post(&app, "/api/v1/users", draft).await.json();
    let url = format!("/api/v1/users/{}", user["userId"].as_str().unwrap());
    let goal = json!({"type": "stack", "stackId": "g-javascript-typescript-angular"});
    post(&app, format!("{url}/goals"), goal).await;
    let view = gap(&app, &url).await;
    let nodes = nodes(&view);
    assert!(nodes.contains(&("JavaScript".into(), 0, "have".into())));
    assert!(nodes.contains(&("React.js".into(), 1, "have".into())));
    assert!(nodes.contains(&("Node.js".into(), 1, "have".into())));
    let path = post(&app, format!("{url}/paths"), json!({})).await.json();
    let known: Vec<&str> = (path["timeline"].as_array().unwrap().iter())
        .filter(|i| i["state"] == "known")
        .map(|i| i["caption"].as_str().unwrap())
        .collect();
    assert_eq!(known, ["You have it", "You have it"]);
}

#[sqlx::test(migrations = false)]
async fn a_known_skill_is_never_learned_twice(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let python = skill_id(&pool, "Python").await;
    let reply = post(
        &app,
        format!("{user}/gap-items"),
        json!({"skillId": python}),
    )
    .await;
    assert_eq!(reply.status, StatusCode::CONFLICT);
    assert_eq!(reply.json()["error"], "You already know Python.");
}

#[sqlx::test(migrations = false)]
async fn an_edit_from_a_stale_page_is_409(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let ids = card_ids(&gap(&app, &user).await);
    let k8s = skill_id(&pool, "Kubernetes").await;
    let stale = json!({"skillId": k8s, "expectedVersion": 1});
    let reply = post(&app, format!("{user}/gap-items"), stale).await;
    assert_eq!(reply.status, StatusCode::CONFLICT);
    post(&app, format!("{user}/paths"), json!({})).await;
    let url = format!("{user}/gap-items/{}?expectedVersion=0", ids[5]);
    assert_eq!(delete(&app, url).await.status, StatusCode::CONFLICT);
    let url = format!("{user}/gap-items/{}?expectedVersion=1", ids[5]);
    assert_eq!(delete(&app, url).await.status, StatusCode::OK);
    let body = json!({"status": "approved", "expectedVersion": 1});
    let reply = patch(&app, format!("{user}/gap-items/{k8s}"), body).await;
    assert_eq!(reply.status, StatusCode::CONFLICT);
    let body = json!({"status": "maybe"});
    let reply = patch(&app, format!("{user}/gap-items/{k8s}"), body).await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = false)]
async fn removing_the_last_open_step_finishes_the_goal(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let role = json!({"type": "role", "roleId": "Backend Engineer", "stackId": "rust"});
    post(&app, format!("{user}/goals"), role).await;
    let path = post(&app, format!("{user}/paths"), json!({})).await.json();
    let mut steps: Vec<String> = (path["timeline"].as_array().unwrap().iter())
        .filter(|i| i["isStep"] == true)
        .map(|i| i["id"].as_str().unwrap().to_owned())
        .collect();
    // The capstone was built on another goal's path; one skill before it is still open.
    let open = steps.remove(steps.len() - 2);
    for id in &steps {
        finish_step(&pool, &user, id).await;
    }
    let body = json!({"action": "remove", "skillId": open});
    let change = (post(&app, format!("{user}/gap-previews"), body).await).json();
    assert_eq!(change["next"], Value::Null, "{change}");
    assert_eq!(change["ahead"], "This finishes your goal");
    assert_eq!(change["kept"].as_array().unwrap().len(), steps.len());
    let goals = get(app.clone(), &format!("{user}/goals")).await.json();
    assert_eq!(goals["items"][0]["isActive"], true, "a preview is no edit");

    let reply = delete(&app, format!("{user}/gap-items/{open}")).await;
    assert!(reply.status.is_success(), "{}", reply.status);
    let finished: i64 =
        sqlx::query_scalar("SELECT count(*) FROM user_goals WHERE finished_at IS NOT NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(finished, 1);
    let projects = get(app.clone(), &format!("{user}/projects")).await.json();
    let name = "Learning path: Backend Engineer · Rust / Axum";
    assert!(projects.to_string().contains(name), "{projects}");
}
