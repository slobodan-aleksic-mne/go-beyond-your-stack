//! Route 9, `GET /api/v1/onboarding-options`: the wizard's fixed options.

use axum::http::StatusCode;

use crate::support::in_memory::Store;
use crate::support::{get, memory_app};

#[tokio::test]
async fn the_wizard_gets_project_examples_and_optional_skills() {
    let reply = get(memory_app(&Store::seeded()), "/api/v1/onboarding-options").await;
    assert_eq!(reply.status, StatusCode::OK);
    let options = reply.json();
    assert_eq!(options["projectExamples"].as_array().unwrap().len(), 3);
    assert_eq!(options["minSkills"], 0, "a newcomer has no skills yet");
}
