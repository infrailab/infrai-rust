//! `captcha` module.

use crate::client::Client;
use crate::errors::InfraiError;
use crate::transport::{Method, RequestSpec};
use serde_json::Value;

const MODULE: &str = "captcha";

pub struct CaptchaModule { client: Client }

impl CaptchaModule {
    pub fn new(client: Client) -> Self { Self { client } }

    /// Verify a captcha token.
    pub async fn verify(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/captcha/verify", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }

    /// Create a captcha widget.
    pub async fn create_widget(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/captcha/widgets", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }

}
