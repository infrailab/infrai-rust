mod common;

use common::{client_for, Mock};
use serde_json::json;

#[tokio::test]
async fn capture() {
    let mock = Mock::one_shot(200, r#"{"id":"err_1"}"#);
    let c = client_for(&mock.base_url);
    c.error_track().capture(json!({"message":"boom"})).await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/observability/errors");
    assert!(cap.idempotency_key.unwrap().starts_with("idem_"));
}

#[tokio::test]
async fn list() {
    let mock = Mock::one_shot(200, r#"{"groups":[]}"#);
    let c = client_for(&mock.base_url);
    c.error_track().list().await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "GET");
    assert_eq!(cap.path, "/v1/observability/errors/groups");
}

#[tokio::test]
async fn internal_error_not_retryable() {
    let mock = Mock::one_shot(
        500,
        r#"{"error":{"code":"INTERNAL_ERROR","message":"x","module":"error_track"}}"#,
    );
    let c = client_for(&mock.base_url);
    let err = c.error_track().list().await.unwrap_err();
    assert_eq!(err.code(), Some("INTERNAL_ERROR"));
}
