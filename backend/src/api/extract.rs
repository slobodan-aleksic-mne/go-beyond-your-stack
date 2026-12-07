//! The extractors every handler uses. They wrap Axum's own, so a malformed body, query or path
//! answers with an `ErrorBody` (400, 413 or 415) like every other error.

use axum::{
    extract::{FromRequest, FromRequestParts, Request},
    http::request::Parts,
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
