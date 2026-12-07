//! Routes 3–4, `/api/v1/home-stacks`: every chain from a tiers row's language, and the chosen
//! home stack's card with its skills.

use axum::http::StatusCode;

use crate::support::in_memory::Store;
use crate::support::{get, memory_app};

#[tokio::test]
async fn home_stacks_are_chains_searched_and_paged() {
    let app = memory_app(&Store::seeded());
    let page = get(app.clone(), "/api/v1/home-stacks?q=django")
        .await
        .json();
    assert_eq!(page["total"], 1);
    let django = &page["items"][0];
    assert_eq!(django["value"], "Python / Django");
    assert_eq!(django["depth"], 1);
    assert_eq!(django["detail"], "Python → Django");
    assert!(django.get("hint").is_none(), "only a language has a hint");
    let python = get(app.clone(), "/api/v1/home-stacks?q=python&limit=1")
        .await
        .json();
    assert_eq!(python["items"][0]["hint"], "Language");
    assert_eq!(python["nextCursor"], "1");
    let bad = get(app, "/api/v1/home-stacks?limit=99").await;
    assert_eq!(bad.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn the_card_lists_the_skills_at_one_year_and_level_three() {
    let app = memory_app(&Store::seeded());
    let card = get(app.clone(), "/api/v1/home-stacks/Python%20%2F%20Django")
        .await
        .json();
    assert_eq!(card["kind"], "Framework on Python");
    assert_eq!(card["skills"][1]["name"], "Django");
    assert_eq!(
        (&card["skills"][0]["years"], &card["skills"][0]["level"]),
        (&1.0.into(), &3.into())
    );
    assert!(card["skills"][0]["skillId"].as_str().is_some());
    let unknown = get(app, "/api/v1/home-stacks/Cobol").await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
}
