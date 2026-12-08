//! The error body every 4xx and 5xx response carries (DTOS.md "Conventions"); `error.rs` fills it.

use std::collections::BTreeMap;

use serde::Serialize;
use ts_rs::TS;

/// Every 4xx and 5xx body (backend/DTOS.md).
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ErrorBody {
    /// The message for people (generic for 5xx).
    pub error: String,
    /// A stable value the client branches on.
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
    /// Malformed JSON, query or path (400).
    BadRequest,
    /// This browser is not signed in (401).
    SignedOut,
    /// Unknown or foreign id, or an unknown API path (404).
    NotFound,
    /// The path exists, but not for this method (405).
    MethodNotAllowed,
    /// The request took longer than 30 s (408).
    Timeout,
    /// A concurrent change or a forbidden state change (409).
    Conflict,
    /// The body is over the limit (413).
    PayloadTooLarge,
    /// A JSON route got another content type (415).
    UnsupportedMediaType,
    /// A validation failure with `fields` (422).
    Invalid,
    /// An AI-only action while AI is off or failing (503).
    AiUnavailable,
    /// Anything unexpected (500).
    Internal,
}
