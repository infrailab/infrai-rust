//! `ai_video` module — text-to-video generation jobs.
//!
//! Wire-level module id is `ai-video`.

use crate::client::Client;
use crate::errors::InfraiError;
use crate::transport::{Method, RequestSpec};
use serde_json::Value;

const MODULE: &str = "ai-video";

/// AI video module — async job submission + status polling.
pub struct AiVideoModule {
    client: Client,
}

impl AiVideoModule {
    /// Build a new module façade. Use [`crate::Client::ai_video`] in normal code.
    pub fn new(client: Client) -> Self { Self { client } }

    /// Submit a new generation job.
    ///
    /// `POST /v1/video/generate`
    pub async fn generate(&self, body: Value) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, "/v1/video/generate", MODULE).body(body);
        self.client.inner.transport.execute(req).await
    }

    /// Poll job status.
    ///
    /// `GET /v1/video/jobs/{job_id}`
    pub async fn status(&self, job_id: &str) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Get, &format!("/v1/video/jobs/{}", job_id), MODULE);
        self.client.inner.transport.execute(req).await
    }

    /// Cancel an in-flight job. Idempotent.
    ///
    /// `POST /v1/video/jobs/{job_id}/cancel`
    pub async fn cancel(&self, job_id: &str) -> Result<Value, InfraiError> {
        let req = RequestSpec::new(Method::Post, &format!("/v1/video/jobs/{}/cancel", job_id), MODULE)
            .body(serde_json::json!({}));
        self.client.inner.transport.execute(req).await
    }
}
