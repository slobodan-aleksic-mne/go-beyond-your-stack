//! Route 50, `…/paths/{path_id}/progress-reports`: the Progress check of the current path.

use axum::Router;
use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::api::skill_checklist_item::mark_done;
use crate::api::user_gap_item::{ana_elixir, card_ids, gap};
use crate::support::ana::new_user;
use crate::support::{delete, get, patch, pg_app, post};

/// The id of the user's latest path version.
pub async fn latest_path(app: &Router, user: &str) -> String {
    let paths = get(app.clone(), &format!("{user}/paths")).await.json();
    let items = paths["items"].as_array().unwrap();
    items.last().unwrap()["id"].as_str().unwrap().to_owned()
}

/// The report of the user's latest path.
pub async fn report(app: &Router, user: &str) -> Value {
    let path = latest_path(app, user).await;
    let url = format!("{user}/paths/{path}/progress-reports");
    let reply = get(app.clone(), &url).await;
    assert_eq!(reply.status, StatusCode::OK);
    reply.json()["items"][0].clone()
}

#[sqlx::test(migrations = false)]
async fn a_new_path_starts_with_its_first_step_and_no_banner(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    post(&app, format!("{user}/paths"), json!({})).await;
    let r = report(&app, &user).await;
    assert_eq!(r["next"]["action"], "See where it sits on your path");
    assert_ne!(r["next"]["exercise"]["items"], json!([]));
    assert_eq!(
        (r["canChangeGoal"].clone(), r["doneBanner"].clone()),
        (json!(true), Value::Null)
    );
    assert_eq!(
        (r["levelCheck"].clone(), r["lastChange"].clone()),
        (Value::Null, Value::Null)
    );
    assert_eq!(r["changes"]["openDiffId"], "v0-v1");
    assert_eq!(
        r["changes"]["diffs"][0]["impact"]["title"],
        "What this meant for you"
    );
    assert_eq!(r["stats"]["stepsDone"], 0);
    assert_eq!(r["after"][0]["locked"], true);
    assert_eq!(r["schedule"]["perWeek"], "7.5 h a week");
    assert_ne!(r["schedule"]["finish"], Value::Null);
    assert_eq!(r["schedule"]["behind"], Value::Null);
    assert_eq!(r["badges"]["earned"], 0);
}

#[sqlx::test(migrations = false)]
async fn a_step_done_asks_for_the_level_and_a_new_version_shows_once(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let ids = card_ids(&gap(&app, &user).await);
    post(&app, format!("{user}/paths"), json!({})).await;
    assert_eq!(mark_done(&app, &user, &ids[0]).await, StatusCode::CREATED);
    let r = report(&app, &user).await;
    assert!(
        r["doneBanner"]["title"]
            .as_str()
            .unwrap()
            .contains("is done")
    );
    assert_eq!(r["levelCheck"]["options"].as_array().unwrap().len(), 5);
    assert_eq!(
        r["levelCheck"]["quiz"]["available"], true,
        "AI assistance is on"
    );
    patch(
        &app,
        format!("{user}/settings/ai-assistance"),
        json!({"value": false}),
    )
    .await;
    let off = report(&app, &user).await["levelCheck"]["quiz"].clone();
    assert_eq!(off["available"], false);
    assert!(
        off["text"]
            .as_str()
            .unwrap()
            .starts_with("AI assistance is off")
    );
    patch(
        &app,
        format!("{user}/settings/ai-assistance"),
        json!({"value": true}),
    )
    .await;
    assert_eq!(r["stats"]["stepsDone"], 1);
    let level = patch(
        &app,
        format!("{user}/skills/{}", ids[0]),
        json!({"level": 3}),
    )
    .await;
    assert_eq!(level.status, StatusCode::OK, "{:?}", level.json());
    let open = patch(
        &app,
        format!("{user}/skills/{}", ids[1]),
        json!({"level": 3}),
    )
    .await;
    assert_eq!(
        open.status,
        StatusCode::NOT_FOUND,
        "its step is not done yet"
    );
    let r = report(&app, &user).await;
    assert_eq!(r["levelChanges"][0]["change"], "Lv 0 → 3");
    assert!(
        r["doneBanner"]["text"]
            .as_str()
            .unwrap()
            .starts_with("Level set to 3.")
    );
    let last = ids.last().unwrap();
    let reply = delete(&app, format!("{user}/gap-items/{last}")).await;
    assert_eq!(reply.status, StatusCode::OK);
    let r = report(&app, &user).await;
    assert_eq!(r["changes"]["currentVersion"], 2);
    assert_eq!(r["changes"]["openDiffId"], "v1-v2");
    assert_ne!(r["pathChanged"], Value::Null);
    assert_eq!(r["lastChange"]["version"], "v1 → v2");
    let path = latest_path(&app, &user).await;
    let seen = json!({"isChangeSeen": true});
    patch(&app, format!("{user}/paths/{path}"), seen).await;
    let r = report(&app, &user).await;
    assert_eq!(r["pathChanged"], Value::Null, "seen");
    assert_ne!(r["lastChange"], Value::Null, "kept under the changes");
}

#[sqlx::test(migrations = false)]
async fn missed_study_days_put_the_plan_behind(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    post(&app, format!("{user}/paths"), json!({})).await;
    for sql in [
        "UPDATE users SET plan_started_on = current_date - 14",
        "UPDATE user_paths SET created_at = now() - interval '14 days'",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    let r = report(&app, &user).await;
    let behind = &r["schedule"]["behind"];
    assert!(behind["title"].as_str().unwrap().starts_with("You missed"));
    let restart = post(&app, format!("{user}/schedule-restarts"), json!({})).await;
    assert_eq!(restart.status, StatusCode::CREATED);
    assert_eq!(
        restart.json()["behind"],
        Value::Null,
        "the plan starts again today"
    );
    sqlx::query("UPDATE user_paths SET created_at = now()")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(report(&app, &user).await["schedule"]["behind"], Value::Null);
}

#[sqlx::test(migrations = false)]
async fn a_finished_path_offers_its_stack_as_home(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = new_user(&app, "Mia").await;
    let goal = json!({"type": "stack", "stackId": "rust-lang"});
    post(&app, format!("{user}/goals"), goal).await;
    let path = post(&app, format!("{user}/paths"), json!({})).await.json();
    for item in path["timeline"].as_array().unwrap() {
        if item["isStep"] == true {
            mark_done(&app, &user, item["id"].as_str().unwrap()).await;
        }
    }
    let r = report(&app, &user).await;
    assert_eq!(
        (r["next"].clone(), r["canChangeGoal"].clone()),
        (Value::Null, json!(false))
    );
    assert_eq!(r["homeStackOffer"]["stack"], "Rust");
    // The finished stack and its badge are on Profile, and the header asks for the next goal.
    let profile = get(app.clone(), &user).await.json();
    let tagline = profile["tagline"].as_str().unwrap();
    assert!(tagline.starts_with("Rust is complete."), "{tagline}");
    assert_eq!(profile["badgesToEarn"], Value::Null);
    let badge = &profile["badges"][0];
    assert_eq!(
        (&badge["title"], &badge["icon"]),
        (&json!("Rust"), &json!("rust"))
    );
    assert!(badge["hint"].as_str().unwrap().contains("Boss: "));
    let experience = get(app.clone(), &format!("{user}/projects")).await.json();
    let stack = &experience["stacks"][0];
    assert_eq!(
        (&stack["name"], &stack["canLearn"]),
        (&json!("Rust"), &json!(false))
    );
    assert!(stack["period"].as_str().unwrap().starts_with("Finished "));
    assert_eq!(stack["skills"][0]["learned"]["label"], "Learned on path");
    assert_eq!(r["schedule"]["finish"]["date"], "Done");
    assert_eq!(r["levelCheck"], Value::Null, "the capstone has no level");
    assert!(
        r["doneBanner"]["text"]
            .as_str()
            .unwrap()
            .ends_with("complete.")
    );
}

#[sqlx::test(migrations = false)]
async fn only_a_version_of_the_current_path_has_a_report(pool: PgPool) {
    let (app, user) = ana_elixir(&pool).await;
    let none = uuid::Uuid::now_v7();
    let url = format!("{user}/paths/{none}/progress-reports");
    assert_eq!(get(app.clone(), &url).await.status, StatusCode::NOT_FOUND);
    post(&app, format!("{user}/paths"), json!({})).await;
    assert_eq!(get(app.clone(), &url).await.status, StatusCode::NOT_FOUND);
}
