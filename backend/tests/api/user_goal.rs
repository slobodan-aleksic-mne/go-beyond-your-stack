//! Routes 36–37, `/api/v1/users/{user_id}/goals`: the current goal's card, choosing a goal,
//! resuming an unfinished one, and the finished goal with the home stack offer.

use axum::Router;
use axum::http::StatusCode;
use backend::domain::stack_plan::edits::{AddedSkill, GapEdit};
use backend::domain::stack_plan::steps::{XP_PER_HOUR, steps_of};
use backend::domain::user_path::{NewPath, PathChangeKind, PathDiff};
use backend::domain::{UserGoalId, UserId};
use backend::ports::{
    SkillCompletionRepository, UserGapItemRepository, UserGoalRepository, UserPathRepository,
};
use backend::repositories::postgres::{
    PgSkillCompletionRepository, PgUserGapItemRepository, PgUserGoalRepository,
    PgUserPathRepository,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::ana::{ana_draft, new_user};
use crate::support::in_memory::Store;
use crate::support::{catalog, get, pg_app, post};

/// Ana (home stack Python / Django) on Postgres; returns the app and her URL.
async fn ana(pool: &PgPool) -> (Router, String) {
    let app = pg_app(pool).await;
    let user = post(&app, "/api/v1/users", ana_draft(&Store::seeded()))
        .await
        .json();
    let url = format!("/api/v1/users/{}", user["userId"].as_str().unwrap());
    (app, url)
}

/// Chooses `choice` and returns the reply's status and body.
async fn choose(app: &Router, user: &str, choice: Value) -> (StatusCode, Value) {
    let reply = post(app, format!("{user}/goals"), choice).await;
    (reply.status, reply.json())
}

#[sqlx::test(migrations = false)]
async fn a_new_user_has_no_goal_and_an_unknown_user_is_404(pool: PgPool) {
    let (app, user) = ana(&pool).await;
    let list = get(app.clone(), &format!("{user}/goals")).await.json();
    assert_eq!(list, json!({"items": [], "homeStackOffer": null}));
    let nobody = format!("/api/v1/users/{}", Uuid::nil());
    assert_eq!(
        get(app.clone(), &format!("{nobody}/goals")).await.status,
        StatusCode::NOT_FOUND
    );
    let (status, _) = choose(&app, &nobody, json!({"type": "stack", "stackId": "rust"})).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = false)]
async fn a_stack_goal_shows_its_card_before_the_path_is_built(pool: PgPool) {
    let (app, user) = ana(&pool).await;
    let reply = post(
        &app,
        format!("{user}/goals"),
        json!({"type": "stack", "stackId": "elixir"}),
    )
    .await;
    assert_eq!(reply.status, StatusCode::CREATED);
    let goal = reply.json();
    let location = reply.headers["location"].to_str().unwrap().to_owned();
    assert_eq!(
        location,
        format!("{user}/goals/{}", goal["id"].as_str().unwrap())
    );
    assert_eq!(goal["typeLabel"], "Your goal · New stack");
    assert_eq!(goal["title"], "Elixir / Phoenix");
    assert_eq!(goal["distance"], "far");
    assert_eq!(goal["progressLabel"], "No learning path yet");
    assert_eq!(goal["progressCount"], Value::Null);
    assert_eq!(
        goal["primary"],
        json!({"label": "Open the gap analysis", "to": "/gap"})
    );
    assert_eq!(goal["changeLabel"], "Change goal");
    assert_eq!(goal["carryOver"]["headStart"], "38% head start");
    assert_eq!(goal["carryOver"]["items"].as_array().unwrap().len(), 3);
    assert_eq!(
        (goal["isActive"].clone(), goal["pathId"].clone()),
        (json!(true), Value::Null)
    );
    let list = get(app.clone(), &format!("{user}/goals")).await.json();
    assert_eq!(list["items"][0], goal);
}

#[sqlx::test(migrations = false)]
async fn roles_and_projects_take_their_stack_and_switching_back_resumes(pool: PgPool) {
    let (app, user) = ana(&pool).await;
    let role = json!({"type": "role", "roleId": "Backend Engineer", "stackId": "rust"});
    let (status, first) = choose(&app, &user, role.clone()).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(first["typeLabel"], "Your goal · Role");
    assert_eq!(first["title"], "Backend Engineer · Rust / Axum");
    let project = json!({"type": "project", "description": "  A live chat  "});
    let (_, chat) = choose(&app, &user, project).await;
    assert_eq!(
        chat["typeLabel"],
        "Your goal · Project · built with Elixir / Phoenix"
    );
    assert_eq!(chat["title"], "A live chat");
    let (_, again) = choose(&app, &user, role).await;
    assert_eq!(
        again["id"], first["id"],
        "an unfinished identical goal is resumed"
    );
    let list = get(app.clone(), &format!("{user}/goals")).await.json();
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
    assert_eq!(list["items"][0]["id"], first["id"]);
}

#[sqlx::test(migrations = false)]
async fn unknown_stacks_roles_and_empty_projects_are_422(pool: PgPool) {
    let (app, user) = ana(&pool).await;
    for (choice, field) in [
        (json!({"type": "stack", "stackId": "cobol"}), "goal"),
        (
            json!({"type": "role", "roleId": "Wizard", "stackId": "rust"}),
            "goal",
        ),
        (
            json!({"type": "role", "roleId": "Backend Engineer"}),
            "goal",
        ),
        (
            json!({"type": "project", "description": "  "}),
            "description",
        ),
        (
            json!({"type": "project", "description": "x", "stackId": "cobol"}),
            "goal",
        ),
    ] {
        let (status, body) = choose(&app, &user, choice.clone()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{choice}");
        assert!(body["fields"][field].is_string(), "{choice}: {body}");
    }
    // A body that names no goal type is malformed, like every unreadable body.
    let (status, _) = choose(&app, &user, json!({"type": "job"})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = false)]
async fn a_finished_goal_says_where_it_was_saved_and_offers_the_home_stack(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = new_user(&app, "Mia").await;
    let (_, goal) = choose(
        &app,
        &user,
        json!({"type": "stack", "stackId": "rust-lang"}),
    )
    .await;
    let user_id = UserId(user.rsplit('/').next().unwrap().parse().unwrap());
    let goal_id = UserGoalId(goal["id"].as_str().unwrap().parse().unwrap());
    let plan = &catalog().plans["rust-lang"];
    let completions = PgSkillCompletionRepository::new(pool.clone());
    let steps = steps_of(plan);
    for step in &steps {
        completions
            .complete(user_id, step.skill_id, 5)
            .await
            .unwrap();
    }
    let diff = PathDiff {
        change: PathChangeKind::First,
        names: String::new(),
        hours: 0,
        kept: Vec::new(),
        lines: Vec::new(),
        place: String::new(),
    };
    let path = NewPath {
        reason: "first".into(),
        steps: Vec::new(),
        diff,
        finish: None,
    };
    let saved = PgUserPathRepository::new(pool.clone())
        .create(user_id, goal_id, &path)
        .await
        .unwrap();
    let list = get(app.clone(), &format!("{user}/goals")).await.json();
    let card = &list["items"][0];
    assert_eq!(card["typeLabel"], "Finished goal · New stack");
    assert_eq!(
        (card["isActive"].clone(), card["primary"].clone()),
        (json!(false), Value::Null)
    );
    assert_eq!(card["pathId"], saved.id.0.to_string());
    assert_eq!(card["changeLabel"], "Choose your next goal");
    assert_eq!(card["progressPercent"], 100);
    let hours: u32 = steps.iter().map(|s| u32::from(s.hours)).sum();
    assert_eq!(card["finished"]["title"], "Rust is complete");
    assert!(
        card["finished"]["text"]
            .as_str()
            .unwrap()
            .contains(&format!("{} XP", hours * XP_PER_HOUR))
    );
    assert_eq!(
        card["finished"]["savedIn"],
        "Saved under Profile → Experience → Stacks learned."
    );
    assert_eq!(list["homeStackOffer"]["stack"], "Rust");
    assert_eq!(list["homeStackOffer"]["action"], "Make Rust my home stack");
}

#[sqlx::test(migrations = false)]
async fn distances_follow_the_home_stack_and_a_lost_plan_is_a_server_error(pool: PgPool) {
    let (app, user) = ana(&pool).await;
    let (_, php) = choose(&app, &user, json!({"type": "stack", "stackId": "php"})).await;
    let (_, go) = choose(&app, &user, json!({"type": "stack", "stackId": "go"})).await;
    assert_eq!(
        (php["distance"].clone(), go["distance"].clone()),
        (json!("close"), json!("medium"))
    );
    sqlx::query("UPDATE user_goals SET stack_id = 'cobol' WHERE active")
        .execute(&pool)
        .await
        .unwrap();
    let reply = get(app, &format!("{user}/goals")).await;
    assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
}

#[sqlx::test(migrations = false)]
async fn a_long_project_description_is_cut_for_the_title(pool: PgPool) {
    let (app, user) = ana(&pool).await;
    let description = "A chat ".repeat(40);
    let (status, goal) = choose(
        &app,
        &user,
        json!({"type": "project", "description": description}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(goal["title"].as_str().unwrap().chars().count(), 120);
}

#[sqlx::test(migrations = false)]
async fn the_next_goal_after_a_finished_one_loads(pool: PgPool) {
    let app = pg_app(&pool).await;
    let user = new_user(&app, "Mia").await;
    let (_, first) = choose(
        &app,
        &user,
        json!({"type": "stack", "stackId": "rust-lang"}),
    )
    .await;
    let user_id = UserId(user.rsplit('/').next().unwrap().parse().unwrap());
    let goal_id = UserGoalId(first["id"].as_str().unwrap().parse().unwrap());
    let completions = PgSkillCompletionRepository::new(pool.clone());
    for step in steps_of(&catalog().plans["rust-lang"]) {
        completions
            .complete(user_id, step.skill_id, 5)
            .await
            .unwrap();
    }
    let git = catalog().nodes.iter().find(|n| n.name == "Git").unwrap().id;
    let added = [GapEdit::Add(Box::new(AddedSkill {
        skill_id: git,
        name: "Git".into(),
        after_capstone: false,
        reason: None,
        custom: None,
    }))];
    let gap = PgUserGapItemRepository::new(pool.clone());
    gap.save(user_id, goal_id, &added, None, 0).await.unwrap();
    completions.complete(user_id, git, 3).await.unwrap();
    PgUserGoalRepository::new(pool.clone())
        .finish(user_id, goal_id, None)
        .await
        .unwrap();
    let (status, next) = choose(&app, &user, json!({"type": "stack", "stackId": "rust"})).await;
    assert_eq!(
        (status, next["title"].clone()),
        (StatusCode::CREATED, json!("Rust / Axum"))
    );
    assert_ne!(next["id"], first["id"]);
    let view = get(app.clone(), &format!("{user}/gap-items")).await.json();
    let nodes = view["tree"]["nodes"].as_array().unwrap();
    let learned = nodes.iter().filter(|n| n["caption"] == "Already learned");
    assert!(
        learned.count() > 1,
        "the finished Rust steps stand on the left"
    );
}
