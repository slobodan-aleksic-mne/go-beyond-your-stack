//! Models for tests: one that answers with a fixed reply and counts its calls.

use std::sync::atomic::{AtomicUsize, Ordering};

use async_trait::async_trait;
use backend::ports::{LlmClient, LlmError, LlmRequest};
use serde_json::Value;

/// Answers every call with `reply` and counts the calls.
#[derive(Debug)]
pub struct Scripted {
    reply: Result<Value, LlmError>,
    calls: AtomicUsize,
}

impl Scripted {
    /// A model that always answers `reply`.
    pub fn new(reply: Result<Value, LlmError>) -> Self {
        Self {
            reply,
            calls: AtomicUsize::new(0),
        }
    }

    /// How often it was asked.
    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl LlmClient for Scripted {
    async fn complete(&self, _request: &LlmRequest) -> Result<Value, LlmError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.reply.clone()
    }
}
