//! HTTP transport — async reqwest client + retry policy.

pub mod http;
pub mod retry;

pub use http::{HttpTransport, RequestSpec, Method};
pub use retry::{RetryPolicy, backoff_delay_ms};
