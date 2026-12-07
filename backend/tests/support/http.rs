//! Calls to the app without a network, and their replies.

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode},
};
use http_body_util::BodyExt;
use tower::ServiceExt;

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
    send(app, "GET", uri, None).await
}

/// `POST uri` with a JSON body.
pub async fn post(app: &Router, uri: impl Into<String>, json: serde_json::Value) -> Reply {
    send(app.clone(), "POST", uri, Some(json)).await
}

/// `PATCH uri` with a JSON body.
pub async fn patch(app: &Router, uri: impl Into<String>, json: serde_json::Value) -> Reply {
    send(app.clone(), "PATCH", uri, Some(json)).await
}

/// `PUT uri` with a JSON body.
pub async fn put(app: &Router, uri: impl Into<String>, json: serde_json::Value) -> Reply {
    send(app.clone(), "PUT", uri, Some(json)).await
}

/// `DELETE uri`.
pub async fn delete(app: &Router, uri: impl Into<String>) -> Reply {
    send(app.clone(), "DELETE", uri, None).await
}

/// `method uri` through `app` with an optional JSON body.
pub async fn send(
    app: Router,
    method: &str,
    uri: impl Into<String>,
    json: Option<serde_json::Value>,
) -> Reply {
    let builder = Request::builder().method(method).uri(uri.into());
    let request = match json {
        Some(json) => builder
            .header("content-type", "application/json")
            .body(Body::from(json.to_string())),
        None => builder.body(Body::empty()),
    };
    let response = app.oneshot(request.unwrap()).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    Reply {
        status,
        headers,
        text: String::from_utf8(bytes.to_vec()).unwrap(),
    }
}
