//! `OpenAiCompatibleProvider`: `POST {LLM_BASE_URL}/chat/completions` (`OpenAI`, Claude's
//! compatible endpoint, Ollama). It never sends `response_format` (Claude rejects
//! `json_object`) and never logs the key, headers or prompts.

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::json;

use super::Provider;
use crate::config::{LlmConfig, Secret};
use crate::ports::{LlmError, LlmRequest};

/// Tokens on top of the answer's own limit: models that think first (Claude 5 by default, and
/// this endpoint cannot turn it down) count their thinking toward `max_tokens`.
const THINKING_ROOM: u32 = 4_000;

/// A provider at an OpenAI-compatible endpoint.
#[derive(Debug, Clone)]
pub struct OpenAiCompatibleProvider {
    http: reqwest::Client,
    url: String,
    model: String,
    key: Secret,
}

/// The part of a chat completion the provider reads.
#[derive(Deserialize)]
struct Completion {
    choices: Vec<Choice>,
    #[serde(default)]
    usage: Usage,
}

/// What the reply cost, for the log.
#[derive(Deserialize, Default)]
struct Usage {
    #[serde(default)]
    completion_tokens: u32,
}

/// One choice.
#[derive(Deserialize)]
struct Choice {
    message: Message,
    /// "stop", or "length" when the token limit cut the reply off.
    #[serde(default)]
    finish_reason: Option<String>,
}

/// Its message.
#[derive(Deserialize)]
struct Message {
    /// Missing when the model wrote nothing.
    #[serde(default)]
    content: Option<String>,
}

impl OpenAiCompatibleProvider {
    /// The provider `config` names, with its own HTTP client (timeouts live in `ResilientLlm`).
    #[must_use]
    pub fn new(config: &LlmConfig) -> Self {
        Self {
            http: reqwest::Client::new(),
            url: format!("{}/chat/completions", config.base_url.trim_end_matches('/')),
            model: config.model.clone(),
            key: config.api_key.clone(),
        }
    }
}

#[async_trait]
impl Provider for OpenAiCompatibleProvider {
    async fn send(&self, request: &LlmRequest) -> Result<String, LlmError> {
        let body = json!({
            "model": self.model,
            "max_tokens": request.max_tokens + THINKING_ROOM,
            "messages": [
                {"role": "system", "content": request.system},
                {"role": "user", "content": request.user},
            ],
        });
        let sent = self
            .http
            .post(&self.url)
            .bearer_auth(self.key.expose())
            .json(&body);
        // Errors keep the status only: a body or URL could echo the request.
        let reply = sent.send().await.map_err(unavailable)?;
        let status = reply.status();
        if status.is_server_error() || status.as_u16() == 429 {
            return Err(LlmError::Unavailable(status.to_string()));
        }
        if !status.is_success() {
            return Err(LlmError::Rejected(status.to_string()));
        }
        let completion: Completion = reply.json().await.map_err(malformed)?;
        let (task, tokens) = (request.task.as_str(), completion.usage.completion_tokens);
        tracing::info!(task, tokens, "the AI replied");
        let first = completion.choices.into_iter().next();
        let choice = first.ok_or(LlmError::Malformed("no choices in the reply".into()))?;
        if choice.finish_reason.as_deref() == Some("length") {
            return Err(LlmError::Malformed("cut off at the token limit".into()));
        }
        (choice.message.content).ok_or(LlmError::Malformed("an empty reply".into()))
    }
}

/// A request that never got an answer.
fn unavailable(error: reqwest::Error) -> LlmError {
    LlmError::Unavailable(error.without_url().to_string())
}

/// An answer that is not a chat completion.
fn malformed(error: reqwest::Error) -> LlmError {
    LlmError::Malformed(error.without_url().to_string())
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    use super::*;
    use crate::config::LlmProvider;
    use crate::ports::LlmTask;

    /// Answers one request with `status` and `body` on a local port; returns the base URL and
    /// the request as received.
    fn serve(status: u16, body: &'static str) -> (String, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/v1/", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut seen = Vec::new();
            let mut buf = [0u8; 4096];
            // The headers, then as many body bytes as content-length says.
            while !complete(&seen) {
                let n = stream.read(&mut buf).unwrap();
                seen.extend_from_slice(&buf[..n]);
            }
            let reply = format!(
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(reply.as_bytes()).unwrap();
            String::from_utf8_lossy(&seen).into_owned()
        });
        (url, handle)
    }

    /// True once `seen` holds the headers and the whole body.
    fn complete(seen: &[u8]) -> bool {
        let text = String::from_utf8_lossy(seen);
        let Some((head, body)) = text.split_once("\r\n\r\n") else {
            return false;
        };
        let length = (head.lines())
            .find_map(|l| {
                l.to_ascii_lowercase()
                    .strip_prefix("content-length: ")
                    .map(str::to_owned)
            })
            .and_then(|n| n.trim().parse::<usize>().ok())
            .unwrap_or(0);
        body.len() >= length
    }

    fn provider(base_url: String) -> OpenAiCompatibleProvider {
        let config = LlmConfig {
            provider: LlmProvider::Real,
            base_url,
            model: "claude-haiku-5-5".into(),
            api_key: Secret::new("test-key"),
        };
        OpenAiCompatibleProvider::new(&config)
    }

    fn request() -> LlmRequest {
        LlmRequest {
            task: LlmTask::Quiz,
            system: "Rules".into(),
            user: "Facts".into(),
            max_tokens: 99,
        }
    }

    async fn answer(status: u16, body: &'static str) -> (Result<String, LlmError>, String) {
        let (url, server) = serve(status, body);
        let result = provider(url).send(&request()).await;
        (result, server.join().unwrap())
    }

    #[tokio::test]
    async fn a_completion_is_its_first_message() {
        let body = r#"{"choices": [{"message": {"content": "{\"a\": 1}"}}]}"#;
        let (result, seen) = answer(200, body).await;
        assert_eq!(result, Ok(r#"{"a": 1}"#.to_owned()));
        assert!(seen.starts_with("POST /v1/chat/completions"));
        assert!(seen.contains("authorization: Bearer test-key"));
        assert!(seen.contains("\"model\":\"claude-haiku-5-5\""));
        assert!(!seen.contains("response_format"));
        assert!(
            seen.contains("\"max_tokens\":4099"),
            "the answer's 99 plus room to think"
        );
    }

    #[tokio::test]
    async fn a_reply_cut_off_or_without_text_is_malformed() {
        let cut = r#"{"choices": [{"finish_reason": "length", "message": {"content": "{\"a\""}}],
            "usage": {"completion_tokens": 4099}}"#;
        let error = LlmError::Malformed("cut off at the token limit".into());
        assert_eq!(answer(200, cut).await.0, Err(error));
        let empty = r#"{"choices": [{"finish_reason": "stop", "message": {"content": null}}]}"#;
        let error = LlmError::Malformed("an empty reply".into());
        assert_eq!(answer(200, empty).await.0, Err(error));
    }

    #[tokio::test]
    async fn failures_are_told_apart() {
        let unavailable = |r: &Result<String, LlmError>| matches!(r, Err(LlmError::Unavailable(_)));
        assert!(unavailable(&answer(503, "{}").await.0));
        assert!(unavailable(&answer(429, "{}").await.0));
        assert!(matches!(
            answer(401, "{}").await.0,
            Err(LlmError::Rejected(_))
        ));
        assert!(matches!(
            answer(200, "not json").await.0,
            Err(LlmError::Malformed(_))
        ));
        let empty = answer(200, r#"{"choices": []}"#).await.0;
        assert_eq!(
            empty,
            Err(LlmError::Malformed("no choices in the reply".into()))
        );
    }

    #[tokio::test]
    async fn an_unreachable_provider_is_unavailable() {
        let closed = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", closed.local_addr().unwrap());
        drop(closed);
        let result = provider(url).send(&request()).await;
        assert!(matches!(result, Err(LlmError::Unavailable(_))));
    }
}
