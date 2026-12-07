//! `harden()`: the limits and headers every response gets, applied once in `lib.rs`.

use std::time::Duration;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{HeaderName, HeaderValue, Method, StatusCode, header},
};
use tower_http::{
    cors::CorsLayer, limit::RequestBodyLimitLayer, set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer,
};

/// What a JSON body may weigh. The CV upload route raises it to `UPLOAD_LIMIT` for itself.
pub const BODY_LIMIT: usize = 64 * 1024;
/// The hard cap for any request, uploads included.
pub const UPLOAD_LIMIT: usize = 2 * 1024 * 1024;
/// How long a request may take before it is answered with 408 (the LLM budget ends first).
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Only this origin's scripts, styles, fonts and images; inline styles for Tailwind; no framing.
const CSP: &str = "default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; \
                   object-src 'none'; base-uri 'none'; frame-ancestors 'none'";

/// Body limits, request timeout, security headers, and CORS only for a configured dev origin
/// (same-origin in Docker, so no CORS at all there).
pub fn harden(router: Router, cors_origin: Option<&str>) -> Router {
    let header = |name: HeaderName, value: &'static str| {
        SetResponseHeaderLayer::overriding(name, HeaderValue::from_static(value))
    };
    let router = router
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .layer(RequestBodyLimitLayer::new(UPLOAD_LIMIT))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            REQUEST_TIMEOUT,
        ))
        .layer(header(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .layer(header(header::X_FRAME_OPTIONS, "DENY"))
        .layer(header(header::REFERRER_POLICY, "no-referrer"))
        .layer(header(header::CONTENT_SECURITY_POLICY, CSP));
    match cors_origin.and_then(|origin| origin.parse::<HeaderValue>().ok()) {
        Some(origin) => router.layer(
            CorsLayer::new()
                .allow_origin(origin)
                .allow_methods([
                    Method::GET,
                    Method::POST,
                    Method::PUT,
                    Method::PATCH,
                    Method::DELETE,
                ])
                .allow_headers([header::CONTENT_TYPE]),
        ),
        None => router,
    }
}

#[cfg(test)]
mod tests {
    use axum::routing::get;

    use super::*;
    use crate::api::testing::{call, request};

    fn router(cors: Option<&str>) -> Router {
        harden(Router::new().route("/", get(|| async { "ok" })), cors)
    }

    #[tokio::test]
    async fn every_response_has_the_security_headers() {
        let reply = call(router(None), request("GET", "/", None)).await;
        let header = |name: &str| reply.headers[name].to_str().unwrap().to_owned();
        assert_eq!(header("x-content-type-options"), "nosniff");
        assert_eq!(header("x-frame-options"), "DENY");
        assert_eq!(header("referrer-policy"), "no-referrer");
        assert!(header("content-security-policy").starts_with("default-src 'self'"));
    }

    #[tokio::test]
    async fn cors_only_for_the_configured_origin() {
        let preflight = |router| {
            let mut req = request("OPTIONS", "/", None);
            let headers = req.headers_mut();
            headers.insert("origin", HeaderValue::from_static("http://localhost:5173"));
            headers.insert(
                "access-control-request-method",
                HeaderValue::from_static("PATCH"),
            );
            call(router, req)
        };
        let allowed = preflight(router(Some("http://localhost:5173"))).await;
        assert_eq!(
            allowed.headers["access-control-allow-origin"],
            "http://localhost:5173"
        );
        let closed = preflight(router(None)).await;
        assert!(closed.headers.get("access-control-allow-origin").is_none());
        let invalid = preflight(router(Some("bad\norigin"))).await;
        assert!(invalid.headers.get("access-control-allow-origin").is_none());
    }
}
