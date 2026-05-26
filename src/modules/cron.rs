//! `cron` module.

use crate::client::Client;
use crate::errors::InfraiError;
use crate::transport::{Method, RequestSpec};
use serde_json::Value;

const MODULE: &str = "cron";

pub struct CronModule { client: Client }

impl CronModule {
    pub fn new(client: Client) -> Self { Self { client } }

    /// Create a cron job.
    pub async fn create(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/scheduling/cron", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }

    /// List cron jobs.
    pub async fn list(&self) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Get, "/v1/scheduling/cron", MODULE);
        self.client.inner.transport.execute(req).await
    }

    /// Delete a cron job.
    pub async fn delete(&self, id: &str) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Delete, &format!("/v1/scheduling/cron/{}", id), MODULE);
        self.client.inner.transport.execute(req).await
    }
}
