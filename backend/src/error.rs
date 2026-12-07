//! The last step of the error chain: `ServiceError` (or a rejected request) → HTTP status and
//! `ErrorBody`. 5xx answers carry a generic message; the details go to `tracing` only.

use std::collections::BTreeMap;

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use ts_rs::TS;

use crate::services::ServiceError;

/// Every 4xx and 5xx body (backend/DTOS.md).
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ErrorBody {
    pub error: String,
    pub code: ErrorCode,
    /// 422 only: one message per invalid field.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub fields: Option<BTreeMap<String, String>>,
}

/// A stable value the client can branch on; the message is for people.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ErrorCode {
    BadRequest,
    NotFound,
    Conflict,
    PayloadTooLarge,
    UnsupportedMediaType,
    Invalid,
    AiUnavailable,
    Internal,
}

#[derive(Debug)]
pub enum ApiError {
    Service(ServiceError),
    /// The request never reached a service: bad JSON, query or path, or an unknown route.
    Request {
        status: StatusCode,
        code: ErrorCode,
        message: String,
    },
}

impl ApiError {
    /// An Axum extractor rejection: 413 and 415 keep their status, everything else is a 400
    /// (wrong JSON types included; 422 is reserved for the services' field checks).
    #[must_use]
    pub fn rejected(status: StatusCode, message: String) -> Self {
        let (status, code) = match status {
            StatusCode::PAYLOAD_TOO_LARGE => (status, ErrorCode::PayloadTooLarge),
            StatusCode::UNSUPPORTED_MEDIA_TYPE => (status, ErrorCode::UnsupportedMediaType),
            _ => (StatusCode::BAD_REQUEST, ErrorCode::BadRequest),
        };
        Self::Request {
            status,
            code,
            message,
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
                ServiceError::AiUnavailable(reason) => (
                    StatusCode::SERVICE_UNAVAILABLE,
                    ErrorCode::AiUnavailable,
                    reason,
                    None,
                ),
                ServiceError::Internal(source) => {
                    tracing::error!(error = %source, "request failed");
                    let message = "Something went wrong on our side.".to_owned();
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        ErrorCode::Internal,
                        message,
                        None,
                    )
                }
            },
        };
        (
            status,
            Json(ErrorBody {
                error,
                code,
                fields,
            }),
        )
            .into_response()
    }
}

pub type ApiResult<T> = Result<T, ApiError>;
