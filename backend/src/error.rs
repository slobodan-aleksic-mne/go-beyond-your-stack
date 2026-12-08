//! The last step of the error chain: `ServiceError` (or a rejected request) → HTTP status and
//! `ErrorBody` (`api/dto/error.rs`). 5xx answers carry a generic message; the details go to `tracing` only.

use crate::api::dto::error::{ErrorBody, ErrorCode};
use crate::services::ServiceError;
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

/// The only message a 5xx answer ever carries.
const INTERNAL: &str = "Something went wrong on our side.";

/// What a handler can fail with: a service's error, or a request that never reached one.
#[derive(Debug)]
pub enum ApiError {
    /// A use case failed.
    Service(ServiceError),
    /// The request never reached a service: bad JSON, query or path, or an unknown route.
    Request {
        /// The status to answer with.
        status: StatusCode,
        /// The stable code.
        code: ErrorCode,
        /// The message for people.
        message: String,
    },
}

impl ApiError {
    /// An Axum extractor rejection: 413 and 415 keep their status, any other client error is a
    /// 400 (wrong JSON types included; 422 is reserved for the services' field checks). A
    /// server-side rejection (a route wired wrongly) is a logged, generic 500.
    #[must_use]
    pub fn rejected(status: StatusCode, message: String) -> Self {
        let (status, code) = match status {
            StatusCode::PAYLOAD_TOO_LARGE => (status, ErrorCode::PayloadTooLarge),
            StatusCode::UNSUPPORTED_MEDIA_TYPE => (status, ErrorCode::UnsupportedMediaType),
            _ if status.is_server_error() => {
                tracing::error!(%status, error = %message, "request rejected by the server");
                return Self::from_status(StatusCode::INTERNAL_SERVER_ERROR);
            }
            _ => (StatusCode::BAD_REQUEST, ErrorCode::BadRequest),
        };
        Self::Request {
            status,
            code,
            message,
        }
    }

    /// A bare status from a layer (timeout, body cap, method, panic) as an `ErrorBody`.
    #[must_use]
    pub fn from_status(status: StatusCode) -> Self {
        let (code, message) = match status {
            StatusCode::NOT_FOUND => (ErrorCode::NotFound, "Not found."),
            StatusCode::METHOD_NOT_ALLOWED => (
                ErrorCode::MethodNotAllowed,
                "This method is not allowed here.",
            ),
            StatusCode::REQUEST_TIMEOUT => (ErrorCode::Timeout, "The request took too long."),
            StatusCode::PAYLOAD_TOO_LARGE => {
                (ErrorCode::PayloadTooLarge, "The request is too large.")
            }
            StatusCode::UNSUPPORTED_MEDIA_TYPE => (ErrorCode::UnsupportedMediaType, "Send JSON."),
            _ if status.is_server_error() => (ErrorCode::Internal, INTERNAL),
            _ => (ErrorCode::BadRequest, "The request is not valid."),
        };
        Self::Request {
            status,
            code,
            message: message.to_owned(),
        }
    }

    /// An `/api/…` path no route serves.
    #[must_use]
    pub fn route_not_found() -> Self {
        Self::Request {
            status: StatusCode::NOT_FOUND,
            code: ErrorCode::NotFound,
            message: "There is no such API route.".into(),
        }
    }
}

impl From<ServiceError> for ApiError {
    fn from(error: ServiceError) -> Self {
        Self::Service(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, error, fields) = match self {
            Self::Request {
                status,
                code,
                message,
            } => (status, code, message, None),
            Self::Service(error) => match error {
                ServiceError::NotFound(entity) => {
                    let message = format!("This {entity} does not exist.");
                    (StatusCode::NOT_FOUND, ErrorCode::NotFound, message, None)
                }
                ServiceError::Invalid(fields) => {
                    let message = "Check the highlighted fields.".to_owned();
                    (
                        StatusCode::UNPROCESSABLE_ENTITY,
                        ErrorCode::Invalid,
                        message,
                        Some(fields.into_map()),
                    )
                }
                ServiceError::Conflict(reason) => {
                    (StatusCode::CONFLICT, ErrorCode::Conflict, reason, None)
                }
                ServiceError::SignedOut => {
                    let message = "Sign in first.".to_owned();
                    (
                        StatusCode::UNAUTHORIZED,
                        ErrorCode::SignedOut,
                        message,
                        None,
                    )
                }
                ServiceError::AiUnavailable(reason) => {
                    let status = StatusCode::SERVICE_UNAVAILABLE;
                    (status, ErrorCode::AiUnavailable, reason, None)
                }
                ServiceError::Internal(source) => {
                    tracing::error!(error = %source, "request failed");
                    let status = StatusCode::INTERNAL_SERVER_ERROR;
                    (status, ErrorCode::Internal, INTERNAL.to_owned(), None)
                }
            },
        };
        let body = ErrorBody {
            error,
            code,
            fields,
        };
        (status, Json(body)).into_response()
    }
}

/// What every handler returns.
pub type ApiResult<T> = Result<T, ApiError>;

#[cfg(test)]
mod tests {
    use axum::body::to_bytes;
    use serde_json::{Value, json};

    use super::*;
    use crate::domain::FieldErrors;
    use crate::ports::RepoError;

    async fn reply(error: ApiError) -> (StatusCode, Value) {
        let response = error.into_response();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[tokio::test]
    async fn every_service_error_has_its_status_and_code() {
        let mut fields = FieldErrors::default();
        fields.add("name", "This field is required.");
        let cases = [
            (
                ServiceError::NotFound("goal"),
                404,
                "not_found",
                "This goal does not exist.",
            ),
            (
                ServiceError::Invalid(fields),
                422,
                "invalid",
                "Check the highlighted fields.",
            ),
            (
                ServiceError::Conflict("stale".into()),
                409,
                "conflict",
                "stale",
            ),
            (
                ServiceError::AiUnavailable("AI is off.".into()),
                503,
                "ai_unavailable",
                "AI is off.",
            ),
        ];
        for (error, status, code, message) in cases {
            let (got, body) = reply(error.into()).await;
            assert_eq!(got.as_u16(), status);
            assert_eq!(
                (body["code"].as_str(), body["error"].as_str()),
                (Some(code), Some(message))
            );
        }
    }

    #[tokio::test]
    async fn only_a_422_carries_fields() {
        let mut fields = FieldErrors::default();
        fields.add("level", "Pick a level from 1 to 5.");
        let (_, body) = reply(ServiceError::Invalid(fields).into()).await;
        assert_eq!(
            body["fields"],
            json!({"level": "Pick a level from 1 to 5."})
        );
        let (_, body) = reply(ServiceError::Conflict("stale".into()).into()).await;
        assert!(body.get("fields").is_none());
    }

    #[tokio::test]
    async fn a_server_error_never_shows_its_details() {
        let secret = RepoError::Corrupt("password=hunter2".into());
        let (status, body) = reply(ServiceError::from(secret).into()).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            body,
            json!({"error": "Something went wrong on our side.", "code": "internal"})
        );
    }

    #[tokio::test]
    async fn rejections_keep_413_and_415_and_the_rest_is_400() {
        let cases = [
            (StatusCode::PAYLOAD_TOO_LARGE, 413, "payload_too_large"),
            (
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                415,
                "unsupported_media_type",
            ),
            (StatusCode::UNPROCESSABLE_ENTITY, 400, "bad_request"),
        ];
        for (status, expected, code) in cases {
            let (got, body) = reply(ApiError::rejected(status, "why".into())).await;
            assert_eq!(
                (got.as_u16(), body["code"].as_str()),
                (expected, Some(code))
            );
        }
        let (status, body) = reply(ApiError::rejected(
            StatusCode::INTERNAL_SERVER_ERROR,
            "no {user_id} param".into(),
        ))
        .await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            body,
            json!({"error": "Something went wrong on our side.", "code": "internal"})
        );
        let (status, body) = reply(ApiError::route_not_found()).await;
        assert_eq!(
            (status, body["code"].as_str()),
            (StatusCode::NOT_FOUND, Some("not_found"))
        );
    }

    #[tokio::test]
    async fn a_bare_status_gets_its_code_and_a_plain_message() {
        let cases = [
            (404, "not_found"),
            (405, "method_not_allowed"),
            (408, "timeout"),
            (413, "payload_too_large"),
            (415, "unsupported_media_type"),
            (418, "bad_request"),
            (502, "internal"),
        ];
        for (status, code) in cases {
            let status = StatusCode::from_u16(status).unwrap();
            let (got, body) = reply(ApiError::from_status(status)).await;
            assert_eq!((got, body["code"].as_str()), (status, Some(code)));
            assert_ne!(body["error"].as_str(), Some(""));
        }
    }
}
