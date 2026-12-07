//! Route 1, `GET /api/health`, and what every request through the whole app gets: the JSON 404
//! for unknown API paths, the React client for every other path, and the security headers.

use axum::http::StatusCode;
use serde_json::json;

use crate::support::{get, test_app};

#[tokio::test]
async fn health_is_ok_and_ai_online_with_a_provider() {
    let reply = get(test_app(&[]), "/api/health").await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.json(), json!({"status": "ok", "ai": "online"}));
}

#[tokio::test]
async fn ai_is_unavailable_with_the_failing_provider() {
    let reply = get(test_app(&[("LLM_PROVIDER", "failing")]), "/api/health").await;
    assert_eq!(reply.json(), json!({"status": "ok", "ai": "unavailable"}));
}

#[tokio::test]
async fn an_unknown_api_path_is_a_json_404() {
    for path in ["/api/v1/nope", "/api/health/extra", "/api", "/api/"] {
        let reply = get(test_app(&[]), path).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(reply.json()["code"], "not_found", "{path}");
    }
}

#[tokio::test]
async fn other_paths_serve_the_react_client() {
    let asset = get(test_app(&[]), "/assets/app.js").await;
    assert_eq!(
        (asset.status, asset.text.as_str()),
        (StatusCode::OK, "console.log('app')")
    );
    for route in ["/", "/profile", "/progress/step"] {
        let page = get(test_app(&[]), route).await;
        assert_eq!(page.status, StatusCode::OK, "{route}");
        assert!(page.text.contains("<title>app</title>"), "{route}");
    }
}

#[tokio::test]
async fn every_response_is_hardened() {
    for path in ["/api/health", "/api/v1/nope", "/profile"] {
        let reply = get(test_app(&[]), path).await;
        assert_eq!(reply.headers["x-frame-options"], "DENY", "{path}");
        assert_eq!(reply.headers["x-content-type-options"], "nosniff", "{path}");
    }
}
