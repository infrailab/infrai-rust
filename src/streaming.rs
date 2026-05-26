//! SSE / chunked-streaming responses.
//!
//! All long-running LLM / image / video / pdf endpoints return SSE chunks in
//! the canonical envelope:
//!
//! ```text
//! event: chunk
//! data: {"index":0,"delta":"Hello"}
//!
//! event: chunk
//! data: {"index":1,"delta":" world"}
//!
//! event: done
//! data: {"usage":{"input_tokens":3,"output_tokens":2}}
//! ```

use crate::errors::InfraiError;
use eventsource_stream::Eventsource;
use futures::stream::{Stream, StreamExt};
use serde::Deserialize;
use serde_json::Value;
use std::pin::Pin;

#[derive(Debug, Clone, Deserialize)]
pub struct StreamChunk {
    /// Event name: `chunk`, `done`, `error`, etc.
    #[serde(default)]
    pub event: String,
    /// Decoded JSON payload of the `data:` line.
    #[serde(default)]
    pub data: Value,
}

impl StreamChunk {
    pub fn is_done(&self) -> bool {
        self.event == "done"
    }

    pub fn delta(&self) -> Option<&str> {
        self.data.get("delta").and_then(|v| v.as_str())
    }
}

pub type ChunkStream = Pin<Box<dyn Stream<Item = Result<StreamChunk, InfraiError>> + Send>>;

/// Convert a reqwest::Response into a typed stream.
pub fn into_chunk_stream(response: reqwest::Response) -> ChunkStream {
    let s = response
        .bytes_stream()
        .eventsource()
        .map(|res| match res {
            Ok(ev) => {
                let data: Value =
                    serde_json::from_str(&ev.data).unwrap_or(Value::String(ev.data.clone()));
                Ok(StreamChunk { event: ev.event, data })
            }
            Err(e) => Err(InfraiError::Network(format!("sse: {e}"))),
        });
    Box::pin(s)
}
