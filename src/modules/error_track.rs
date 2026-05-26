//! `error_track` module.

use crate::client::Client;
use crate::errors::InfraiError;
use crate::transport::{Method, RequestSpec};
use serde_json::Value;

const MODULE: &str = "error_track";

pub struct ErrorTrackModule { client: Client }

impl ErrorTrackModule {
    pub fn new(client: Client) -> Self { Self { client } }

    /// Capture an error event.
    pub async fn capture(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/observability/errors", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }

    /// List error groups.
    pub async fn list(&self) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Get, "/v1/observability/errors/groups", MODULE);
        self.client.inner.transport.execute(req).await
    }
}
