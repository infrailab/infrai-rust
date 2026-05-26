//! Error types — `InfraiError` + 273 generated error codes.
//!
//! The 273-code registry is auto-generated from `infrai-spec/errors/registry.yaml`
//! and re-exported below. **Never invent a new code** — the server will reject
//! anything not in the registry and downstream tooling treats it as a contract
//! break.

#![allow(non_camel_case_types, dead_code)]

use thiserror::Error;

// Generated registry (codes + http + retryable + human_hint + backoff).
include!("_generated_errors.rs");

/// Convenience alias matching every other SDK in the family.
pub type ErrorCode = &'static str;

/// The single error type returned by every async fn in this crate.
///
/// `module` is the `infrai_module_id` (e.g. `"ai_runtime"`, `"email"`).
/// `code` is one of `ERROR_CODES` (a closed set of 273 strings — anything else
/// is a contract break).
#[derive(Debug, Error, Clone)]
pub enum InfraiError {
    /// Server returned a structured error with a registered code.
    #[error("[{module}] {code}: {message}")]
    Api {
        module: String,
        code: String,
        http_status: u16,
        retryable: bool,
        message: String,
        request_id: Option<String>,
        /// Server-directed backoff window in milliseconds, sourced (header-first)
        /// from the `Retry-After` HTTP header or `error.retry_after_ms`
        /// (contract.yaml §5). `None` when the server gave no hint.
        retry_after_ms: Option<i64>,
    },

    /// Network / transport error (DNS, TCP, TLS, timeout).
    #[error("network error: {0}")]
    Network(String),

    /// Local validation failed before the request even hit the wire.
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// SDK couldn't parse the server's response.
    #[error("decode error: {0}")]
    Decode(String),

    /// Server returned an unknown error code (contract violation).
    #[error("unknown error code {code} (not in registry)")]
    UnknownCode { code: String },

    /// Configuration error (missing api_key, bad base_url, etc.).
    #[error("config error: {0}")]
    Config(String),
}

impl InfraiError {
    /// `true` if the SDK's automatic retry layer is allowed to retry this error.
    pub fn is_retryable(&self) -> bool {
        match self {
            InfraiError::Api { retryable, .. } => *retryable,
            InfraiError::Network(_) => true,
            _ => false,
        }
    }

    /// Returns the registry code if this is an `Api` error.
    pub fn code(&self) -> Option<&str> {
        match self {
            InfraiError::Api { code, .. } => Some(code.as_str()),
            InfraiError::UnknownCode { code } => Some(code.as_str()),
            _ => None,
        }
    }

    /// Returns the http status if this is an `Api` error.
    pub fn http_status(&self) -> Option<u16> {
        match self {
            InfraiError::Api { http_status, .. } => Some(*http_status),
            _ => None,
        }
    }

    /// Returns the request id if this is an `Api` error (contract.yaml §6:
    /// authoritative in metadata.request_id / error.request_id).
    pub fn request_id(&self) -> Option<&str> {
        match self {
            InfraiError::Api { request_id, .. } => request_id.as_deref(),
            _ => None,
        }
    }

    /// Server-directed retry-after window in milliseconds, if any (contract §5).
    pub fn retry_after_ms(&self) -> Option<i64> {
        match self {
            InfraiError::Api { retry_after_ms, .. } => *retry_after_ms,
            _ => None,
        }
    }
}

/// Resolve a string code to its `ErrorSpec` from the registry, if known.
pub fn lookup(code: &str) -> Option<ErrorSpec> {
    error_registry().into_iter().find(|c| c.code == code)
}

/// Is the given string one of the 273 registered codes?
pub fn is_registered(code: &str) -> bool {
    ERROR_CODES.contains(&code)
}
