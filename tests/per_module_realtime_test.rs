mod common;

use common::{client_for, Mock};
use serde_json::json;

#[tokio::test]
async fn publish() {
    let mock = Mock::one_shot(200, r#"{"ok":true}"#);
    let c = client_for(&mock.base_url);
    c.realtime().publish(json!({"channel":"x","data":"y"})).await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/realtime/publish");
    assert!(cap.idempotency_key.unwrap().starts_with("idem_"));
}

#[tokio::test]
async fn issue_token() {
    let mock = Mock::one_shot(200, r#"{"token":"abc"}"#);
    let c = client_for(&mock.base_url);
    c.realtime().issue_token(json!({"channel":"x"})).await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.path, "/v1/realtime/token");
}

#[tokio::test]
async fn create_channel() {
    let mock = Mock::one_shot(200, r#"{"channel":"x"}"#);
    let c = client_for(&mock.base_url);
    c.realtime().create_channel(json!({"name":"x"})).await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/realtime/channels");
}

#[tokio::test]
async fn quota_exhausted_error() {
    let mock = Mock::one_shot(
        402,
        r#"{"error":{"code":"INSUFFICIENT_CREDIT","message":"empty","module":"realtime"}}"#,
    );
    let c = client_for(&mock.base_url);
    let err = c.realtime().publish(json!({})).await.unwrap_err();
    assert_eq!(err.code(), Some("INSUFFICIENT_CREDIT"));
}
