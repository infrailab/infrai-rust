//! `analytics` module.

use crate::client::Client;
use crate::errors::InfraiError;
use crate::transport::{Method, RequestSpec};
use serde_json::Value;

const MODULE: &str = "analytics";

pub struct AnalyticsModule { client: Client }

impl AnalyticsModule {
    pub fn new(client: Client) -> Self { Self { client } }

    /// Track an analytics event.
    pub async fn track(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/analytics/track", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }
}
