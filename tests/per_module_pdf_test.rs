mod common;

use common::{client_for, Mock};
use serde_json::json;

#[tokio::test]
async fn generate() {
    let mock = Mock::one_shot(200, r#"{"id":"pdf_1","url":"x"}"#);
    let c = client_for(&mock.base_url);
    c.pdf().generate(json!({"html":"<h1>hi</h1>"})).await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/pdf/generate");
    assert!(cap.idempotency_key.unwrap().starts_with("idem_"));
}

#[tokio::test]
async fn vendor_timeout_is_retryable() {
    let mock = Mock::one_shot(
        504,
        r#"{"error":{"code":"VENDOR_TIMEOUT","message":"slow","module":"pdf"}}"#,
    );
    let c = client_for(&mock.base_url);
    let err = c.pdf().generate(json!({"html":"x"})).await.unwrap_err();
    assert_eq!(err.code(), Some("VENDOR_TIMEOUT"));
    assert!(err.is_retryable());
}
