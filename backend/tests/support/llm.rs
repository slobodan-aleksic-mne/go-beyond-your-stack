//! Models for tests: one that answers with a fixed reply and keeps what it was asked.

use std::sync::Mutex;

use async_trait::async_trait;
use backend::ports::{LlmClient, LlmError, LlmRequest};
use serde_json::Value;

/// Answers every call with `reply` and keeps the requests.
#[derive(Debug)]
pub struct Scripted {
    reply: Result<Value, LlmError>,
    asked: Mutex<Vec<LlmRequest>>,
}

impl Scripted {
    /// A model that always answers `reply`.
    pub fn new(reply: Result<Value, LlmError>) -> Self {
        Self {
            reply,
            asked: Mutex::default(),
        }
    }

    /// How often it was asked.
    pub fn calls(&self) -> usize {
        self.asked.lock().unwrap().len()
    }

    /// The requests so far, oldest first.
    pub fn asked(&self) -> Vec<LlmRequest> {
        self.asked.lock().unwrap().clone()
    }
}

#[async_trait]
impl LlmClient for Scripted {
    async fn complete(&self, request: &LlmRequest) -> Result<Value, LlmError> {
        self.asked.lock().unwrap().push(request.clone());
        self.reply.clone()
    }
}
