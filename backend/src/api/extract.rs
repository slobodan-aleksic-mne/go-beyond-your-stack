//! The extractors every handler uses. They wrap Axum's own, so a malformed body, query or path
//! answers with an `ErrorBody` (400, 413 or 415) like every other error.

use axum::{
    extract::{FromRequest, FromRequestParts, Request},
    http::{StatusCode, request::Parts},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use uuid::Uuid;

use crate::domain::UserId;
use crate::error::ApiError;

/// A JSON body in, or a JSON body out.
#[derive(Debug, Clone, Copy, Default)]
pub struct Json<T>(pub T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for Json<T> {
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, ApiError> {
        axum::Json::<T>::from_request(request, state)
            .await
            .map(|axum::Json(value)| Self(value))
            .map_err(|rejection| ApiError::rejected(rejection.status(), rejection.body_text()))
    }
}

impl<T: Serialize> IntoResponse for Json<T> {
    fn into_response(self) -> Response {
        axum::Json(self.0).into_response()
    }
}

/// `201 Created` with the new resource's URL in `Location` and its JSON body.
#[derive(Debug, Clone)]
pub struct Created<T> {
    /// The new resource's URL.
    pub location: String,
    /// The body.
    pub body: T,
}

impl<T: Serialize> IntoResponse for Created<T> {
    fn into_response(self) -> Response {
        let location = [(axum::http::header::LOCATION, self.location)];
        (StatusCode::CREATED, location, axum::Json(self.body)).into_response()
    }
}

/// Query parameters (`?q=&cursor=&limit=`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Query<T>(pub T);

impl<T: DeserializeOwned, S: Send + Sync> FromRequestParts<S> for Query<T> {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        axum::extract::Query::<T>::from_request_parts(parts, state)
            .await
            .map(|axum::extract::Query(value)| Self(value))
            .map_err(|rejection| ApiError::rejected(rejection.status(), rejection.body_text()))
    }
}

/// Path parameters. A malformed id is a 400; an unknown one is the service's 404.
#[derive(Debug, Clone, Copy, Default)]
pub struct Path<T>(pub T);

impl<T: DeserializeOwned + Send, S: Send + Sync> FromRequestParts<S> for Path<T> {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        axum::extract::Path::<T>::from_request_parts(parts, state)
            .await
            .map(|axum::extract::Path(value)| Self(value))
            .map_err(|rejection| ApiError::rejected(rejection.status(), rejection.body_text()))
    }
}

/// The `{user_id}` of every `/v1/users/{user_id}/…` route: the one place that says whose data
/// a request touches (replaced by `AuthUser` if auth is added). Other ids in the same path are
/// ignored here; the handler reads them with `Path`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserParam(pub UserId);

/// The one path parameter `UserParam` reads.
#[derive(Deserialize)]
struct UserIdSegment {
    user_id: Uuid,
}

impl<S: Send + Sync> FromRequestParts<S> for UserParam {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        let Path(UserIdSegment { user_id }) = Path::from_request_parts(parts, state).await?;
        Ok(Self(UserId(user_id)))
    }
}

#[cfg(test)]
mod tests {
    use axum::{
        Router,
        http::StatusCode,
        routing::{get, post},
    };
    use serde_json::{Value, json};

    use super::*;
    use crate::api::testing::{call, request};
    use crate::api::{harden, paging::PageQuery};

    #[derive(Debug, Deserialize, Serialize)]
    struct Named {
        name: String,
    }

    fn router() -> Router {
        let routes = Router::new()
            .route(
                "/named",
                post(|Json(body): Json<Named>| async move { Json(body) }),
            )
            .route(
                "/page",
                get(|Query(q): Query<PageQuery>| async move { Json(json!({"q": q.q})) }),
            )
            .route(
                "/users/{user_id}/skills/{skill_id}",
                get(
                    |UserParam(user): UserParam, Path((_, skill)): Path<(Uuid, Uuid)>| async move {
                        Json(json!({"user": user.0, "skill": skill}))
                    },
                ),
            );
        harden(routes, None)
    }

    fn code(body: &Value) -> &str {
        body["code"].as_str().unwrap()
    }

    #[tokio::test]
    async fn valid_input_reaches_the_handler() {
        let reply = call(
            router(),
            request("POST", "/named", Some(r#"{"name":"Ana"}"#)),
        )
        .await;
        assert_eq!(
            (reply.status, reply.body),
            (StatusCode::OK, json!({"name": "Ana"}))
        );
        let reply = call(router(), request("GET", "/page?q=dja", None)).await;
        assert_eq!(reply.body, json!({"q": "dja"}));
        let (user, skill) = (Uuid::now_v7(), Uuid::now_v7());
        let reply = call(
            router(),
            request("GET", &format!("/users/{user}/skills/{skill}"), None),
        )
        .await;
        assert_eq!(reply.body, json!({"user": user, "skill": skill}));
    }

    #[tokio::test]
    async fn malformed_json_and_wrong_types_are_400() {
        for body in ["{", r#"{"name": 5}"#, "{}"] {
            let reply = call(router(), request("POST", "/named", Some(body))).await;
            assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{body}");
            assert_eq!(code(&reply.body), "bad_request");
        }
    }

    #[tokio::test]
    async fn json_without_its_content_type_is_415() {
        let mut no_type = request("POST", "/named", None);
        *no_type.body_mut() = axum::body::Body::from(r#"{"name":"Ana"}"#);
        let reply = call(router(), no_type).await;
        assert_eq!(
            (reply.status, code(&reply.body)),
            (StatusCode::UNSUPPORTED_MEDIA_TYPE, "unsupported_media_type")
        );
    }

    #[tokio::test]
    async fn a_body_over_64_kb_is_413() {
        let big = format!(r#"{{"name":"{}"}}"#, "a".repeat(70 * 1024));
        let reply = call(router(), request("POST", "/named", Some(&big))).await;
        assert_eq!(
            (reply.status, code(&reply.body)),
            (StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large")
        );
    }

    #[tokio::test]
    async fn a_bad_query_or_path_is_400() {
        let reply = call(router(), request("GET", "/page?limit=many", None)).await;
        assert_eq!(
            (reply.status, code(&reply.body)),
            (StatusCode::BAD_REQUEST, "bad_request")
        );
        let skill = Uuid::now_v7();
        let reply = call(
            router(),
            request("GET", &format!("/users/ana/skills/{skill}"), None),
        )
        .await;
        assert_eq!(
            (reply.status, code(&reply.body)),
            (StatusCode::BAD_REQUEST, "bad_request")
        );
        let reply = call(router(), request("GET", "/users/1/skills/2", None)).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    }
}
