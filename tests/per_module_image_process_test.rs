mod common;

use common::{client_for, Mock};
use serde_json::json;

#[tokio::test]
async fn process() {
    let mock = Mock::one_shot(200, r#"{"id":"img_1"}"#);
    let c = client_for(&mock.base_url);
    c.image_process().process(json!({"ops":["resize"]})).await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/image/process");
    assert!(cap.idempotency_key.unwrap().starts_with("idem_"));
}

#[tokio::test]
async fn metadata() {
    let mock = Mock::one_shot(200, r#"{"width":100}"#);
    let c = client_for(&mock.base_url);
    c.image_process().metadata(json!({"url":"x"})).await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.path, "/v1/image/metadata");
}

#[tokio::test]
async fn invalid_argument_not_retryable() {
    let mock = Mock::one_shot(
        400,
        r#"{"error":{"code":"INVALID_ARGUMENT","message":"bad","module":"image_process"}}"#,
    );
    let c = client_for(&mock.base_url);
    let err = c.image_process().process(json!({})).await.unwrap_err();
    assert_eq!(err.code(), Some("INVALID_ARGUMENT"));
    assert!(!err.is_retryable());
}
