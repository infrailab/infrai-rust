//! AI runtime — LLM chat / completion / embedding.

use crate::client::Client;
use crate::errors::InfraiError;
use crate::transport::{Method, RequestSpec};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const MODULE: &str = "ai_runtime";

pub struct AiRuntimeModule {
    client: Client,
}

impl AiRuntimeModule {
    pub fn new(client: Client) -> Self { Self { client } }

    pub fn chat(&self) -> ChatBuilder { ChatBuilder::new(self.client.clone()) }

    /// Embedding helper. POST /v1/ai/embed (canonical SSOT path; was /embeddings).
    pub async fn embed(&self, model: &str, inputs: Vec<String>) -> Result<Value, InfraiError> {
        let body = json!({"model": model, "input": inputs});
        let (_, path) = crate::routes::resolve("ai.embed", &[]);
        let req = RequestSpec::new(Method::Post, path, MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }
}

/// Builder for a single chat completion.
#[derive(Debug, Clone)]
pub struct ChatBuilder {
    client: Client,
    model: Option<String>,
    messages: Vec<ChatMessage>,
    temperature: Option<f64>,
    max_tokens: Option<u32>,
    stream: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub id: Option<String>,
    pub model: Option<String>,
    #[serde(default)]
    pub choices: Vec<Value>,
    #[serde(default)]
    pub usage: Value,
}

impl ChatBuilder {
    pub(crate) fn new(client: Client) -> Self {
        Self { client, model: None, messages: vec![], temperature: None, max_tokens: None, stream: false }
    }
    pub fn model(mut self, m: impl Into<String>) -> Self { self.model = Some(m.into()); self }
    pub fn system(mut self, c: impl Into<String>) -> Self {
        self.messages.push(ChatMessage { role: "system".into(), content: c.into() });
        self
    }
    pub fn user(mut self, c: impl Into<String>) -> Self {
        self.messages.push(ChatMessage { role: "user".into(), content: c.into() });
        self
    }
    pub fn assistant(mut self, c: impl Into<String>) -> Self {
        self.messages.push(ChatMessage { role: "assistant".into(), content: c.into() });
        self
    }
    pub fn temperature(mut self, t: f64) -> Self { self.temperature = Some(t); self }
    pub fn max_tokens(mut self, n: u32) -> Self { self.max_tokens = Some(n); self }
    pub fn stream(mut self, s: bool) -> Self { self.stream = s; self }

    fn body(&self) -> Value {
        let mut v = json!({
            "model": self.model.as_deref().unwrap_or(""),
            "messages": self.messages,
        });
        if let Some(t) = self.temperature { v["temperature"] = json!(t); }
        if let Some(n) = self.max_tokens { v["max_tokens"] = json!(n); }
        if self.stream { v["stream"] = json!(true); }
        v
    }

    pub async fn send(self) -> Result<ChatResponse, InfraiError> {
        if self.model.is_none() {
            return Err(InfraiError::InvalidInput("model is required".into()));
        }
        if self.messages.is_empty() {
            return Err(InfraiError::InvalidInput("at least one message required".into()));
        }
        let body = self.body();
        // canonical SSOT path (ai.chat): /v1/ai/chat (was /v1/ai/chat/completions).
        let (_, path) = crate::routes::resolve("ai.chat", &[]);
        let req = RequestSpec::new(Method::Post, path, MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }

    /// Returns the canonical request body for inspection / signing.
    pub fn build_body(&self) -> Value { self.body() }
}
