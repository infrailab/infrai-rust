//! Reqwest-backed async HTTP transport.

use crate::errors::{InfraiError, is_registered};
use crate::transport::retry::{RetryPolicy, backoff_delay_ms};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::time::Duration;

#[derive(Debug, Clone, Copy)]
pub enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl Method {
    fn as_reqwest(&self) -> reqwest::Method {
        match self {
            Method::Get => reqwest::Method::GET,
            Method::Post => reqwest::Method::POST,
            Method::Put => reqwest::Method::PUT,
            Method::Patch => reqwest::Method::PATCH,
            Method::Delete => reqwest::Method::DELETE,
        }
    }
}

/// A single outbound HTTP request specification.
#[derive(Debug, Clone)]
pub struct RequestSpec {
    pub method: Method,
    pub path: String,
    pub body: Option<Value>,
    /// Module that owns the capability (e.g. `"ai_runtime"`). Used in error
    /// envelopes.
    pub module: &'static str,
    pub idempotency_key: Option<String>,
    /// Optional per-request BYOK credential header value.
    pub byok: Option<String>,
}

impl RequestSpec {
    pub fn new(method: Method, path: impl Into<String>, module: &'static str) -> Self {
        Self {
            method,
            path: path.into(),
            body: None,
            module,
            idempotency_key: None,
            byok: None,
        }
    }

    pub fn body(mut self, v: Value) -> Self {
        self.body = Some(v);
        self
    }

    pub fn idempotency_key(mut self, k: impl Into<String>) -> Self {
        self.idempotency_key = Some(k.into());
        self
    }

    pub fn byok(mut self, header: String) -> Self {
        self.byok = Some(header);
        self
    }

    /// Auto-assign an idempotency key for any write method that doesn't already
    /// have one.
    pub fn ensure_idempotency(mut self) -> Self {
        let is_write = !matches!(self.method, Method::Get);
        if is_write && self.idempotency_key.is_none() {
            self.idempotency_key = Some(crate::new_idempotency_key());
        }
        self
    }
}

#[derive(Clone)]
pub struct HttpTransport {
    pub base_url: String,
    pub api_key: String,
    pub user_agent: String,
    pub timeout: Duration,
    pub retry: RetryPolicy,
    pub inner: reqwest::Client,
}

impl HttpTransport {
    pub fn new(base_url: String, api_key: String, timeout: Duration, retry: RetryPolicy) -> Result<Self, InfraiError> {
        let inner = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|e| InfraiError::Config(format!("reqwest build: {e}")))?;
        Ok(Self {
            base_url,
            api_key,
            user_agent: format!("infrai-rust/{}", crate::VERSION),
            timeout,
            retry,
            inner,
        })
    }

    /// Execute a request, retry on retryable failures, decode JSON into `T`.
    pub async fn execute<T: DeserializeOwned>(&self, req: RequestSpec) -> Result<T, InfraiError> {
        let req = req.ensure_idempotency();
        let mut attempt = 0u32;
        loop {
            attempt += 1;
            let res = self.send_once(&req).await;
            match res {
                Ok(value) => {
                    let typed: T = serde_json::from_value(value)
                        .map_err(|e| InfraiError::Decode(e.to_string()))?;
                    return Ok(typed);
                }
                Err(err) if err.is_retryable() && attempt < self.retry.max_attempts => {
                    // Server-directed pacing wins over exponential backoff (contract §5).
                    let delay = match err.retry_after_ms() {
                        Some(ms) if ms > 0 => ms as u64,
                        _ => backoff_delay_ms(&self.retry, attempt),
                    };
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                    continue;
                }
                Err(e) => return Err(e),
            }
        }
    }

    /// One-shot raw send. Returns the decoded JSON `Value` or an `InfraiError`.
    async fn send_once(&self, req: &RequestSpec) -> Result<Value, InfraiError> {
        let url = format!("{}{}", self.base_url.trim_end_matches('/'), &req.path);
        let mut rb = self
            .inner
            .request(req.method.as_reqwest(), &url)
            .bearer_auth(&self.api_key)
            .header("User-Agent", &self.user_agent)
            .header("Accept", "application/json");
        if let Some(k) = &req.idempotency_key {
            rb = rb.header("Idempotency-Key", k);
        }
        if let Some(b) = &req.byok {
            rb = rb.header("X-Infrai-Byok", b);
        }
        if let Some(body) = &req.body {
            // Send the *canonical* encoding on the wire (sorted keys, compact,
            // single trailing LF) so the body bytes match the spec's
            // `content_hash` derivation and stay byte-identical to the other
            // SDKs (notably the TypeScript transport). `reqwest::json()` would
            // emit insertion-order, no-trailing-LF bytes and break that.
            let canonical = crate::canonical::to_canonical_bytes(body);
            rb = rb
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(canonical);
        }

        let resp = rb.send().await.map_err(|e| {
            if e.is_timeout() || e.is_connect() {
                InfraiError::Network(format!("{e}"))
            } else {
                InfraiError::Network(format!("{e}"))
            }
        })?;

        let status = resp.status();
        let header_request_id = resp
            .headers()
            .get("x-request-id")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());
        // Retry-After header (seconds, RFC 7231 delta form) → ms, header-first
        // precedence over the body field (contract.yaml §5).
        let header_retry_after_ms = resp
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(parse_retry_after_ms);

        let body_text = resp
            .text()
            .await
            .map_err(|e| InfraiError::Decode(format!("body: {e}")))?;

        if status.is_success() {
            if body_text.is_empty() {
                return Ok(Value::Null);
            }
            let v: Value =
                serde_json::from_str(&body_text).map_err(|e| InfraiError::Decode(e.to_string()))?;
            return Ok(v);
        }

        // Try to parse a structured error envelope:
        //   { "error": { "code", "message", "module", "request_id", "retry_after_ms" } }
        //   (plus a top-level { "metadata": { "request_id" } } on some envelopes)
        let parsed: Option<Value> = serde_json::from_str(&body_text).ok();
        let envelope = parsed.as_ref().and_then(|v| v.get("error").cloned());
        let (code, message, module, env_request_id, body_retry_after_ms) = if let Some(e) = &envelope {
            (
                e.get("code").and_then(|x| x.as_str()).unwrap_or("INTERNAL_ERROR").to_string(),
                e.get("message").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                e.get("module").and_then(|x| x.as_str()).unwrap_or(req.module).to_string(),
                e.get("request_id").and_then(|x| x.as_str()).map(|s| s.to_string()),
                e.get("retry_after_ms").and_then(|x| x.as_i64()),
            )
        } else {
            ("INTERNAL_ERROR".to_string(), body_text.clone(), req.module.to_string(), None, None)
        };

        if !is_registered(&code) {
            return Err(InfraiError::UnknownCode { code });
        }

        // request_id: metadata.request_id / error.request_id authoritative,
        // X-Request-Id header is the fallback (contract.yaml §6).
        let meta_request_id = parsed
            .as_ref()
            .and_then(|v| v.get("metadata"))
            .and_then(|m| m.get("request_id"))
            .and_then(|x| x.as_str())
            .map(|s| s.to_string());
        let request_id = meta_request_id.or(env_request_id).or(header_request_id);

        // Look up retryable from the registry (SSOT). UNAUTHORIZED is non-retryable
        // (bad client key fails fast); VENDOR_AUTH_ERROR is retryable (key rotation).
        let spec = crate::errors::lookup(&code);
        let retryable = spec.as_ref().map(|s| s.retryable).unwrap_or(false);

        // header wins over body field
        let retry_after_ms = header_retry_after_ms.or(body_retry_after_ms);

        Err(InfraiError::Api {
            module,
            code,
            http_status: status.as_u16(),
            retryable,
            message,
            request_id,
            retry_after_ms,
        })
    }
}

/// Parse an HTTP `Retry-After` header into milliseconds. Supports the
/// delta-seconds form (e.g. `"120"`); returns `None` for HTTP-date / unparseable
/// values so the caller falls back to exponential backoff.
fn parse_retry_after_ms(v: &str) -> Option<i64> {
    let v = v.trim();
    if v.is_empty() {
        return None;
    }
    v.parse::<i64>().ok().map(|secs| secs * 1000)
}
