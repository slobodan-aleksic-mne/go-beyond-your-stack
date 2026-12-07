//! Shared test setup: configuration, app state and in-memory calls to the app.

use std::{fs, path::PathBuf};

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode},
};
use backend::{app, config::Config, state::AppState};
use http_body_util::BodyExt;
use tower::ServiceExt;

/// A configuration from the given variables plus a dummy database URL.
pub fn config(vars: &[(&str, &str)]) -> Config {
    Config::from_lookup(&|name| match name {
        "DATABASE_URL" => Some("postgres://unused".to_owned()),
        _ => vars
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_owned()),
    })
    .unwrap()
}

/// A built React client (`index.html` and one asset) in cargo's per-target test folder, written
/// once and reused, so tests leave nothing in the system temp folder.
pub fn static_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("dist");
    fs::create_dir_all(dir.join("assets")).unwrap();
    fs::write(dir.join("index.html"), "<!doctype html><title>app</title>").unwrap();
    fs::write(dir.join("assets/app.js"), "console.log('app')").unwrap();
    dir
}

/// The whole app as Docker serves it, from the given variables.
pub fn test_app(vars: &[(&str, &str)]) -> Router {
    let config = config(vars);
    app(AppState::build(&config), &static_dir(), None)
}

/// One response: status, headers and the body as text.
#[derive(Debug)]
pub struct Reply {
    /// The status.
    pub status: StatusCode,
    /// The headers.
    pub headers: HeaderMap,
    /// The body as text.
    pub text: String,
}

impl Reply {
    /// The body as JSON.
    pub fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.text).unwrap()
    }
}

/// `GET uri` through `app`, without a network.
pub async fn get(app: Router, uri: &str) -> Reply {
    let response = app
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    Reply {
        status,
        headers,
        text: String::from_utf8(bytes.to_vec()).unwrap(),
    }
}
