//! `public_url` module — short-lived public/tunnel URLs.
//!
//! Wire-level module id is `public-url`.

use crate::client::Client;
use crate::errors::InfraiError;
use crate::transport::{Method, RequestSpec};
use serde_json::Value;

const MODULE: &str = "public-url";

/// Temporary public URL module.
pub struct PublicUrlModule {
    client: Client,
}

impl PublicUrlModule {
    /// Build a new module façade. Use [`crate::Client::public_url`] in normal code.
    pub fn new(client: Client) -> Self { Self { client } }

    /// Allocate a new public URL.
    ///
    /// `POST /v1/public-url`
    pub async fn create(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/public-url", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }

    /// Claim a previously-anonymous URL onto the calling account.
    ///
    /// `POST /v1/public-url/{url_id}/claim`
    pub async fn claim(&self, url_id: &str) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, &format!("/v1/public-url/{}/claim", url_id), MODULE)
            .body(serde_json::json!({}));
        self.client.inner.transport.execute(req).await
    }

    /// Look up a single URL.
    ///
    /// `GET /v1/public-url/{url_id}`
    pub async fn get(&self, url_id: &str) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Get, &format!("/v1/public-url/{}", url_id), MODULE);
        self.client.inner.transport.execute(req).await
    }

    /// Revoke / delete a URL.
    ///
    /// `DELETE /v1/public-url/{url_id}`
    pub async fn revoke(&self, url_id: &str) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Delete, &format!("/v1/public-url/{}", url_id), MODULE);
        self.client.inner.transport.execute(req).await
    }
}
