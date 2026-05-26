//! `pdf` module.

use crate::client::Client;
use crate::errors::InfraiError;
use crate::transport::{Method, RequestSpec};
use serde_json::Value;

const MODULE: &str = "pdf";

pub struct PdfModule { client: Client }

impl PdfModule {
    pub fn new(client: Client) -> Self { Self { client } }

    /// Render HTML/template to PDF.
    pub async fn generate(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/pdf/generate", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }
}
