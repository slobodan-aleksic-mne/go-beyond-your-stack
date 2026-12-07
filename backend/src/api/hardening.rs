//! `harden()`: the limits and headers every response gets, applied once in `lib.rs`.

use std::time::Duration;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{HeaderName, HeaderValue, Method, StatusCode, header},
    middleware::map_response,
    response::{IntoResponse, Response},
};
use tower_http::{
    catch_panic::CatchPanicLayer, cors::CorsLayer, limit::RequestBodyLimitLayer,
    set_header::SetResponseHeaderLayer, timeout::TimeoutLayer,
};

use crate::error::ApiError;

/// What a JSON body may weigh. The CV upload route raises it to `UPLOAD_LIMIT` for itself.
pub const BODY_LIMIT: usize = 64 * 1024;
/// The hard cap for any request, uploads included.
pub const UPLOAD_LIMIT: usize = 2 * 1024 * 1024;
/// How long a request may take before it is answered with 408 (the LLM budget ends first).
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Only this origin's scripts, styles, fonts and images; inline styles for Tailwind; no framing.
const CSP: &str = "default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; \
                   object-src 'none'; base-uri 'none'; frame-ancestors 'none'";

/// Body limits, request timeout, a JSON answer for every error, security headers, and CORS
/// only for a configured dev origin (same-origin in Docker, so no CORS at all there).
pub fn harden(router: Router, cors_origin: Option<HeaderValue>) -> Router {
    let header = |name: HeaderName, value: &'static str| {
        SetResponseHeaderLayer::overriding(name, HeaderValue::from_static(value))
    };
    let router = router
        .layer(CatchPanicLayer::custom(panic_body))
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .layer(RequestBodyLimitLayer::new(UPLOAD_LIMIT))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            REQUEST_TIMEOUT,
        ))
        .layer(map_response(error_body))
        .layer(header(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .layer(header(header::X_FRAME_OPTIONS, "DENY"))
        .layer(header(header::REFERRER_POLICY, "no-referrer"))
        .layer(header(header::CONTENT_SECURITY_POLICY, CSP));
    let Some(origin) = cors_origin else {
        return router;
    };
    let methods = [
        Method::GET,
        Method::POST,
        Method::PUT,
        Method::PATCH,
        Method::DELETE,
    ];
    router.layer(
        CorsLayer::new()
            .allow_origin(origin)
            .allow_methods(methods)
            .allow_headers([header::CONTENT_TYPE]),
    )
}

/// A panicking handler answers with the generic 500 instead of dropping the connection.
fn panic_body(_: Box<dyn std::any::Any + Send + 'static>) -> Response {
    tracing::error!("handler panicked");
    ApiError::from_status(StatusCode::INTERNAL_SERVER_ERROR).into_response()
}

/// Every 4xx and 5xx is an `ErrorBody`: an error a layer answered without JSON (timeout, body
/// cap, wrong method) gets one; JSON errors from the handlers pass unchanged.
async fn error_body(response: Response) -> Response {
    let status = response.status();
    let is_json = response
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|value| value.as_bytes().starts_with(b"application/json"));
    if (status.is_client_error() || status.is_server_error()) && !is_json {
        ApiError::from_status(status).into_response()
    } else {
        response
    }
}

#[cfg(test)]
mod tests {
    use axum::routing::get;

    use super::*;
    use crate::api::testing::{call, request};

    fn router(cors: Option<&'static str>) -> Router {
        let routes = Router::new()
            .route("/", get(|| async { "ok" }))
            .route("/panic", get(|| async { panic!("boom") }));
        harden(routes, cors.map(HeaderValue::from_static))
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
    }

    #[tokio::test]
    async fn a_panic_is_a_generic_json_500() {
        let reply = call(router(None), request("GET", "/panic", None)).await;
        assert_eq!(reply.status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(reply.body["code"], "internal");
        assert_eq!(reply.headers["x-frame-options"], "DENY");
    }

    #[tokio::test]
    async fn bodiless_errors_become_json_and_json_errors_pass() {
        let reply = call(router(None), request("POST", "/", None)).await;
        assert_eq!(
            (reply.status, reply.body["code"].as_str()),
            (StatusCode::METHOD_NOT_ALLOWED, Some("method_not_allowed"))
        );
        let huge = "x".repeat(UPLOAD_LIMIT + 1);
        // A declared length over the cap is refused before the body is read.
        let mut upload = request("POST", "/", Some(&huge));
        upload
            .headers_mut()
            .insert(header::CONTENT_LENGTH, huge.len().into());
        let reply = call(router(None), upload).await;
        assert_eq!(
            (reply.status, reply.body["code"].as_str()),
            (StatusCode::PAYLOAD_TOO_LARGE, Some("payload_too_large"))
        );
        let timeout = Response::builder()
            .status(StatusCode::REQUEST_TIMEOUT)
            .body(axum::body::Body::empty())
            .unwrap();
        assert_eq!(
            error_body(timeout).await.headers()[header::CONTENT_TYPE],
            "application/json"
        );
        let json = ApiError::route_not_found().into_response();
        let passed = error_body(json).await;
        assert_eq!(passed.status(), StatusCode::NOT_FOUND);
    }
}
