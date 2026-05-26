//! `image_process` module.

use crate::client::Client;
use crate::errors::InfraiError;
use crate::transport::{Method, RequestSpec};
use serde_json::Value;

const MODULE: &str = "image_process";

pub struct ImageProcessModule { client: Client }

impl ImageProcessModule {
    pub fn new(client: Client) -> Self { Self { client } }

    /// Run an image pipeline.
    pub async fn process(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/image/process", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }

    /// Read image metadata.
    pub async fn metadata(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/image/metadata", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }
}
