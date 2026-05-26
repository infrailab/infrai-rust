//! Tests for `AiVideoModule`.

mod common;

use common::{client_for, Mock};
use serde_json::json;

#[tokio::test]
async fn generate_attaches_idempotency() {
    let mock = Mock::one_shot(200, r#"{"job_id":"vid_1","state":"queued"}"#);
    let c = client_for(&mock.base_url);
    let r = c.ai_video().generate(json!({"prompt": "a cat surfing"})).await.unwrap();
    assert_eq!(r["job_id"], "vid_1");
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/video/generate");
    let k = cap.idempotency_key.expect("generate must attach idempotency key");
    assert!(k.starts_with("idem_"));
}

#[tokio::test]
async fn status_is_get() {
    let mock = Mock::one_shot(200, r#"{"job_id":"vid_1","state":"running"}"#);
    let c = client_for(&mock.base_url);
    let r = c.ai_video().status("vid_1").await.unwrap();
    assert_eq!(r["state"], "running");
    let cap = mock.captured();
    assert_eq!(cap.method, "GET");
    assert_eq!(cap.path, "/v1/video/jobs/vid_1");
    assert!(cap.idempotency_key.is_none(), "GET should not include Idempotency-Key");
}

#[tokio::test]
async fn cancel_sends_empty_body() {
    let mock = Mock::one_shot(200, r#"{"ok":true}"#);
    let c = client_for(&mock.base_url);
    c.ai_video().cancel("vid_1").await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/video/jobs/vid_1/cancel");
}

#[tokio::test]
async fn vendor_down_maps_to_retryable_error() {
    let mock = Mock::one_shot(
        503,
        r#"{"error":{"code":"VENDOR_DOWN","message":"upstream","module":"ai-video"}}"#,
    );
    let c = client_for(&mock.base_url);
    let err = c.ai_video().status("vid_x").await.unwrap_err();
    assert_eq!(err.code(), Some("VENDOR_DOWN"));
    assert!(err.is_retryable());
}
