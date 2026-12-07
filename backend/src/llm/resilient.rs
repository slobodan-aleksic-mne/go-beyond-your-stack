//! `ResilientLlm`: the one `LlmClient` services get. It caps concurrent calls, times each
//! attempt out, retries once on a timeout, an unavailable provider or a reply without JSON,
//! and extracts the JSON. Worst case 5 s + 2 × 10 s = 25 s, under the 30 s request timeout.

use std::time::Duration;

use async_trait::async_trait;
use serde_json::Value;
use tokio::sync::Semaphore;
use tokio::time::timeout;

use super::Provider;
use super::json::extract_json;
use crate::ports::{LlmClient, LlmError, LlmRequest};

/// How much the wrapper allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Calls at once.
    pub concurrency: usize,
    /// The longest wait for a free slot.
    pub wait: Duration,
    /// The longest one attempt may take.
    pub attempt: Duration,
}

impl Default for Limits {
    /// 4 calls at once, 5 s for a slot, 10 s per attempt.
    fn default() -> Self {
        Self {
            concurrency: 4,
            wait: Duration::from_secs(5),
            attempt: Duration::from_secs(10),
        }
    }
}

/// A provider with limits, one retry and JSON extraction.
#[derive(Debug)]
pub struct ResilientLlm<P> {
    provider: P,
    slots: Semaphore,
    limits: Limits,
}

impl<P: Provider> ResilientLlm<P> {
    /// `provider` within `limits`.
    #[must_use]
    pub fn new(provider: P, limits: Limits) -> Self {
        Self {
            provider,
            slots: Semaphore::new(limits.concurrency),
            limits,
        }
    }

    /// One attempt, timed out, its JSON extracted.
    async fn attempt(&self, request: &LlmRequest) -> Result<Value, LlmError> {
        let reply = timeout(self.limits.attempt, self.provider.send(request))
            .await
            .unwrap_or(Err(LlmError::Timeout))?;
        extract_json(&reply).ok_or(LlmError::Malformed("no JSON in the reply".into()))
    }
}

#[async_trait]
impl<P: Provider> LlmClient for ResilientLlm<P> {
    async fn complete(&self, request: &LlmRequest) -> Result<Value, LlmError> {
        let slot = timeout(self.limits.wait, self.slots.acquire()).await;
        let _slot = slot.ok().and_then(Result::ok).ok_or(LlmError::Busy)?;
        let task = request.task.as_str();
        let reply = match self.attempt(request).await {
            Err(error) if error.is_retryable() => {
                tracing::info!(task, %error, "retrying the AI once");
                self.attempt(request).await
            }
            other => other,
        };
        if let Err(error) = &reply {
            tracing::warn!(task, %error, "AI call failed; the fallback is shown");
        }
        reply
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::ports::LlmTask;
    use serde_json::json;

    /// Replies in order; `None` sleeps past the attempt limit.
    #[derive(Debug)]
    struct Script(Mutex<Vec<Option<Result<String, LlmError>>>>);

    #[async_trait]
    impl Provider for Script {
        async fn send(&self, _request: &LlmRequest) -> Result<String, LlmError> {
            let next = self.0.lock().unwrap().remove(0);
            if let Some(reply) = next {
                reply
            } else {
                tokio::time::sleep(Duration::from_secs(30)).await;
                Ok("{}".into())
            }
        }
    }

    fn llm(replies: Vec<Option<Result<String, LlmError>>>) -> ResilientLlm<Script> {
        let limits = Limits {
            concurrency: 1,
            wait: Duration::from_millis(100),
            attempt: Duration::from_millis(300),
        };
        ResilientLlm::new(Script(Mutex::new(replies)), limits)
    }

    fn request() -> LlmRequest {
        LlmRequest {
            task: LlmTask::Quiz,
            system: String::new(),
            user: String::new(),
            max_tokens: 10,
        }
    }

    #[tokio::test]
    async fn a_reply_is_its_json() {
        let ok = llm(vec![Some(Ok("```json\n{\"a\": 1}\n```".into()))]);
        assert_eq!(ok.complete(&request()).await, Ok(json!({"a": 1})));
    }

    #[tokio::test]
    async fn a_timeout_or_bad_reply_is_retried_once() {
        let slow = llm(vec![None, Some(Ok("[1]".into()))]);
        assert_eq!(slow.complete(&request()).await, Ok(json!([1])));
        let prose = llm(vec![Some(Ok("no".into())), Some(Ok("still no".into()))]);
        let error = prose.complete(&request()).await.unwrap_err();
        assert!(matches!(error, LlmError::Malformed(_)));
        let down = LlmError::Unavailable("503".into());
        let twice = llm(vec![Some(Err(down.clone())), Some(Err(down.clone()))]);
        assert_eq!(twice.complete(&request()).await, Err(down));
        let stuck = llm(vec![None, None]);
        assert_eq!(stuck.complete(&request()).await, Err(LlmError::Timeout));
    }

    #[tokio::test]
    async fn a_refusal_is_not_retried() {
        let refused = LlmError::Rejected("401".into());
        let once = llm(vec![Some(Err(refused.clone())), Some(Ok("{}".into()))]);
        assert_eq!(once.complete(&request()).await, Err(refused));
    }

    #[tokio::test]
    async fn a_full_house_is_busy() {
        let busy = llm(vec![None, None]);
        let _held = busy.slots.acquire().await.unwrap();
        assert_eq!(busy.complete(&request()).await, Err(LlmError::Busy));
    }

    #[test]
    fn the_default_limits_fit_the_request_timeout() {
        let l = Limits::default();
        assert_eq!(l.concurrency, 4);
        assert!(l.wait + l.attempt * 2 < Duration::from_secs(30));
    }
}
