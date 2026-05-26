//! `realtime` module.

use crate::client::Client;
use crate::errors::InfraiError;
use crate::transport::{Method, RequestSpec};
use serde_json::Value;

const MODULE: &str = "realtime";

pub struct RealtimeModule { client: Client }

impl RealtimeModule {
    pub fn new(client: Client) -> Self { Self { client } }

    /// Publish a message to a channel.
    pub async fn publish(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/realtime/publish", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }

    /// Issue a short-lived realtime token.
    pub async fn issue_token(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/realtime/token", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }

    /// Create a channel.
    pub async fn create_channel(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/realtime/channels", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }
}
