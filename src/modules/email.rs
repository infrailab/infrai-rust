//! `email` module.

use crate::client::Client;
use crate::errors::InfraiError;
use crate::transport::{Method, RequestSpec};
use serde_json::Value;

const MODULE: &str = "email";

pub struct EmailModule { client: Client }

impl EmailModule {
    pub fn new(client: Client) -> Self { Self { client } }

    /// Send a transactional email.
    pub async fn send(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/email/send", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }

    /// Fetch a sent email's status.
    pub async fn get(&self, id: &str) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Get, &format!("/v1/email/{}", id), MODULE);
        self.client.inner.transport.execute(req).await
    }

    /// List sent emails.
    pub async fn list(&self) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Get, "/v1/email", MODULE);
        self.client.inner.transport.execute(req).await
    }

    /// Trigger domain verification.
    pub async fn verify_domain(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/email/domains/verify", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }

}
