//! `flag` module.

use crate::client::Client;
use crate::errors::InfraiError;
use crate::transport::{Method, RequestSpec};
use serde_json::Value;

const MODULE: &str = "flag";

pub struct FlagModule { client: Client }

impl FlagModule {
    pub fn new(client: Client) -> Self { Self { client } }

    /// Create / set a feature flag.
    pub async fn create(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/observability/flags", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }

    /// Check whether a flag is enabled.
    pub async fn is_enabled(&self, key: &str) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Get, &format!("/v1/observability/flags/{}", key), MODULE);
        self.client.inner.transport.execute(req).await
    }
}
