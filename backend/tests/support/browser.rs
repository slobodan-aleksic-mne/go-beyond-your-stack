//! Browsers for the tests. Each profile is created in a browser of its own, and a request for
//! `/users/{id}/…` is sent from the browser that last signed in as that user, so a test reads
//! like the client's calls and still passes the real guard. Session calls come from the browser
//! used last. A test of the guard itself sends its own `cookie` header.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::{
    Router,
    body::{Body, Bytes},
    extract::{Request, State},
    http::{HeaderValue, Method, header},
    middleware::{Next, from_fn_with_state},
    response::Response,
};
use http_body_util::BodyExt;

/// The cookies the test browsers keep.
#[derive(Debug, Default)]
struct Jar {
    /// By the id of the user signed in.
    users: HashMap<String, HeaderValue>,
    /// The browser used last.
    last: Option<HeaderValue>,
}

/// `app` as the test browsers see it.
pub fn in_browsers(app: Router) -> Router {
    app.layer(from_fn_with_state(Arc::<Mutex<Jar>>::default(), browse))
}

/// The id after `/users/`, if any.
fn user_in(path: &str) -> Option<&str> {
    path.split_once("/users/")?.1.split('/').next()
}

/// Sends the right browser's cookie, and keeps the one that comes back.
async fn browse(State(jar): State<Arc<Mutex<Jar>>>, mut request: Request, next: Next) -> Response {
    let path = request.uri().path().to_owned();
    // A new profile gets a new browser.
    let is_new = request.method() == Method::POST && path == "/api/v1/users";
    if !is_new && !request.headers().contains_key(header::COOKIE) {
        let jar = jar.lock().unwrap();
        let own = user_in(&path).and_then(|user| jar.users.get(user));
        if let Some(cookie) = own.or(jar.last.as_ref()) {
            request.headers_mut().insert(header::COOKIE, cookie.clone());
        }
    }
    let response = next.run(request).await;
    let Some(cookie) = response.headers().get(header::SET_COOKIE) else {
        return response;
    };
    let pair = cookie.to_str().unwrap().split(';').next().unwrap();
    let cookie = HeaderValue::from_str(pair).unwrap();
    let (parts, body) = response.into_parts();
    let bytes: Bytes = body.collect().await.unwrap().to_bytes();
    let reply: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let id = (reply["userId"].as_str()).or_else(|| reply["user"]["userId"].as_str());
    let mut jar = jar.lock().unwrap();
    jar.users.insert(id.unwrap().to_owned(), cookie.clone());
    jar.last = Some(cookie);
    Response::from_parts(parts, Body::from(bytes))
}
