//! The guard of every user route: Eve knows Mia's id and tries everything with it.

use axum::Router;
use axum::http::{StatusCode, header};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{CURRENT, SESSIONS};
use crate::support::http::{Reply, send_as};
use crate::support::{get, pg_app, post};

const USERS: &str = "/api/v1/users";

/// Creates `name` in a browser of their own; their URL and the browser's cookie.
pub async fn someone(app: &Router, name: &str) -> (String, String) {
    let created = post(app, USERS, json!({ "name": name })).await;
    let id = created.json()["userId"].as_str().unwrap().to_owned();
    (format!("{USERS}/{id}"), cookie(&created))
}

/// The cookie a reply sets, as the browser sends it back.
fn cookie(reply: &Reply) -> String {
    let set = reply.headers[header::SET_COOKIE].to_str().unwrap();
    set.split(';').next().unwrap().to_owned()
}

/// Every `(method, path)` of ROUTES.md for one user, ids filled in.
fn user_routes(user: &str) -> Vec<(String, String)> {
    let id = Uuid::now_v7().to_string();
    (include_str!("../../../ROUTES.md").lines())
        .filter(|line| line.contains("| `/api/v1/users/{user_id}"))
        .map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let path = cells[3].trim_matches('`').split('?').next().unwrap();
            let path = path
                .replace("/api/v1/users/{user_id}", user)
                .replace("checklist-items/{item_id}", "checklist-items/0")
                .replace("{setting_id}", "ai-assistance");
            let filled = path
                .split('/')
                .map(|s| if s.starts_with('{') { &id } else { s });
            (cells[2].to_owned(), filled.collect::<Vec<_>>().join("/"))
        })
        .collect()
}

#[sqlx::test(migrations = false)]
async fn knowing_an_id_opens_no_route(pool: PgPool) {
    let app = pg_app(&pool).await;
    let (mia, own) = someone(&app, "Mia").await;
    let (_, eve) = someone(&app, "Eve").await;
    let before = send_as(&app, &own, "GET", &mia, None).await;
    assert_eq!(before.status, StatusCode::OK);
    let routes = user_routes(&mia);
    assert_eq!(routes.len(), 42, "every user route of ROUTES.md");
    let made_up = format!("session={}", "a".repeat(64));
    for (method, path) in routes {
        let body = (method != "GET" && method != "DELETE").then(|| json!({}));
        for nobody in ["theme=dark", &made_up] {
            let reply = send_as(&app, nobody, &method, &path, body.clone()).await;
            assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{method} {path}");
            assert_eq!(reply.json()["code"], "signed_out");
        }
        let reply = send_as(&app, &eve, &method, &path, body).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{method} {path}");
        // The same answer as for an id nobody has: Eve never learns that Mia exists.
        assert_eq!(reply.json()["error"], "This user does not exist.", "{path}");
    }
    let after = send_as(&app, &own, "GET", &mia, None).await;
    assert_eq!(after.json(), before.json(), "nothing changed");
}

#[sqlx::test(migrations = false)]
async fn a_browser_sees_and_signs_in_to_its_own_profiles_only(pool: PgPool) {
    let app = pg_app(&pool).await;
    let (mia, own) = someone(&app, "Mia").await;
    let (_, eve) = someone(&app, "Eve").await;
    let names = async |cookie: &str| {
        let session = send_as(&app, cookie, "GET", CURRENT, None).await.json();
        let profiles = session["profiles"].as_array().unwrap().clone();
        (profiles.iter().map(|p| p["name"].clone())).collect::<Vec<Value>>()
    };
    assert_eq!(names(&eve).await, ["Eve"]);
    let id = mia.rsplit('/').next().unwrap();
    for cookie in [eve.as_str(), "none=1"] {
        let body = Some(json!({ "userId": id }));
        let stolen = send_as(&app, cookie, "POST", SESSIONS, body).await;
        assert_eq!(stolen.status, StatusCode::NOT_FOUND);
        assert!(!stolen.headers.contains_key(header::SET_COOKIE));
    }
    // Eve signing out leaves Mia signed in; Mia signed out is refused, then comes back.
    send_as(&app, &eve, "DELETE", CURRENT, None).await;
    assert_eq!(send_as(&app, &own, "GET", &mia, None).await.status, 200);
    send_as(&app, &own, "DELETE", CURRENT, None).await;
    assert_eq!(send_as(&app, &own, "GET", &mia, None).await.status, 401);
    let back = send_as(&app, &own, "POST", SESSIONS, Some(json!({ "userId": id }))).await;
    assert_eq!(
        (back.status, cookie(&back)),
        (StatusCode::CREATED, own.clone())
    );
    // A second profile in Mia's browser joins her list, and the first steps aside.
    let second = send_as(&app, &own, "POST", USERS, Some(json!({"name": "Work"}))).await;
    assert_eq!(cookie(&second), own);
    assert_eq!(names(&own).await, ["Mia", "Work"]);
    assert_eq!(send_as(&app, &own, "GET", &mia, None).await.status, 404);
}

#[sqlx::test(migrations = false)]
async fn keys_come_from_the_api_and_only_their_hash_is_stored(pool: PgPool) {
    let app = pg_app(&pool).await;
    let planted = format!("session={}", "b".repeat(64));
    let body = Some(json!({"name": "Mia"}));
    let created = send_as(&app, &planted, "POST", USERS, body).await;
    assert_ne!(cookie(&created), planted, "a made-up key is never used");
    let key = cookie(&created).replace("session=", "");
    let stored: String = sqlx::query_scalar("SELECT row_to_json(s)::text FROM sessions s")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!stored.contains(&key), "{stored}");
    let malformed = get(app, "/api/v1/users/nope").await;
    assert_eq!(malformed.status, StatusCode::BAD_REQUEST);
}
