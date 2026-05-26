//! `sms` module.

use crate::client::Client;
use crate::errors::InfraiError;
use crate::transport::{Method, RequestSpec};
use serde_json::Value;

const MODULE: &str = "sms";

pub struct SmsModule { client: Client }

impl SmsModule {
    pub fn new(client: Client) -> Self { Self { client } }

    /// Send an SMS.
    pub async fn send(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/sms/send", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }

    /// Fetch SMS status.
    pub async fn get(&self, id: &str) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Get, &format!("/v1/sms/{}", id), MODULE);
        self.client.inner.transport.execute(req).await
    }

    /// List sent SMS.
    pub async fn list(&self) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Get, "/v1/sms", MODULE);
        self.client.inner.transport.execute(req).await
    }

}
