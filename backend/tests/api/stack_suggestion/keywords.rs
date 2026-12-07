//! Route 8's keyword match: the nearest stacks when no word matches, and a skill of a plan
//! matching as well as a stack's name.

use backend::ports::LlmError;
use serde_json::json;

use super::{app_answering, keys, suggest};

#[tokio::test]
async fn no_matching_word_offers_the_nearest_stacks() {
    let app = app_answering(Err(LlmError::Off));
    let body = json!({"description": "Something for my team", "homeStack": "Python / Django"});
    let s = suggest(&app, body).await;
    assert_eq!(keys(&s).len(), 2);
    assert_eq!(
        s["stacks"][0]["reason"],
        "Closest to your home stack in the skill graph."
    );
    assert_eq!(s["stacks"][0]["distance"], "close");
}

#[tokio::test]
async fn a_skill_in_a_plan_matches_too_and_ties_keep_the_list_order() {
    let app = app_answering(Err(LlmError::Off));
    let body = json!({"description": "Jobs on OTP & GenServer, data in Ecto, built with Elixir",
        "homeStack": "Python / Django"});
    let s = suggest(&app, body).await;
    let reasons: Vec<&str> = (s["stacks"].as_array().unwrap().iter())
        .map(|x| x["reason"].as_str().unwrap())
        .collect();
    assert_eq!(
        (keys(&s)[..2].to_vec(), &reasons[..2]),
        (
            vec!["elixir-lang", "elixir"],
            &["Matches “Elixir” (its name)."; 2][..]
        ),
        "both plans have Ecto and OTP: a tie keeps the list's order, language first"
    );
    let body = json!({"description": "Something with Ecto", "homeStack": "Python / Django"});
    let s = suggest(&app, body).await;
    assert_eq!(
        s["stacks"][0]["reason"],
        "Matches “Ecto” (a skill in its plan)."
    );
}

#[tokio::test]
async fn without_a_home_stack_nothing_is_called_closest() {
    let app = app_answering(Err(LlmError::Off));
    let s = suggest(&app, json!({"description": "Ready to go live"})).await;
    assert_eq!(keys(&s).len(), 2);
    let first = &s["stacks"][0];
    assert_eq!(
        (&first["reason"], &first["distance"]),
        (
            &json!("A common starting point in the skill graph."),
            &json!(null)
        )
    );
}
