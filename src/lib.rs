//! # infrai
//!
//! Unified online infrastructure SDK for the AI-agent era.
//!
//! One key, one wallet, one bill — across the GA-14 surface plus internal
//! façades: `ai_runtime`, `email`, `sms`, `pdf`, `image_process`, `captcha`,
//! `realtime`, `cron`, `flag`, `error_track`, `analytics`, `account_billing`,
//! `ai_video`, `public_url`.
//!
//! (`deploy` / `db` / `auth` archived 2026-05-24 — R9 Phase 3 candidates.)
//!
//! ## Quick start
//! ```no_run
//! # #[cfg(feature = "http")]
//! # async fn run() -> Result<(), infrai::InfraiError> {
//! let client = infrai::Client::builder()
//!     .api_key("sk_live_xxx")
//!     .build()?;
//!
//! let resp = client.ai_runtime()
//!     .chat()
//!     .model("gpt-4o-mini")
//!     .user("Hello!")
//!     .send()
//!     .await?;
//! println!("{:?}", resp);
//! # Ok(())
//! # }
//! ```
//!
//! ## Thread safety
//! [`Client`] is `Send + Sync` and is meant to be cloned cheaply (it wraps an
//! `Arc`). It is **safe to share across threads / tasks**; the SDK keeps **zero
//! mutable internal state** beyond an immutable config.

#![doc(html_root_url = "https://docs.rs/infrai/0.2.0")]
#![allow(clippy::needless_doctest_main)]

/// The SDK release version (matches `Cargo.toml`).
pub const VERSION: &str = "0.2.0";

pub mod canonical;
pub mod byok;
pub mod discovery;
pub mod enums;
pub mod errors;
pub mod routes;

#[cfg(feature = "http")]
pub mod streaming;

#[cfg(feature = "http")]
pub mod transport;

#[cfg(feature = "http")]
pub mod client;

#[cfg(feature = "http")]
pub mod modules;

// Re-exports — the public surface every consumer reaches for.
pub use errors::{InfraiError, ErrorCode, error_registry, ErrorSpec, ERROR_CODES, RETRY_POLICY_DEFAULT, lookup, is_registered};

#[cfg(feature = "http")]
pub use client::{Client, ClientBuilder, ClientConfig};

/// Generate a fresh idempotency key (UUID v4, prefixed with `idem_`).
///
/// Every write API in this SDK automatically attaches one of these if the
/// caller doesn't supply one. Idempotency is computed server-side as
/// `sha256(account_id + idempotency_key + capability + content_hash)`.
pub fn new_idempotency_key() -> String {
    format!("idem_{}", uuid::Uuid::new_v4())
}
