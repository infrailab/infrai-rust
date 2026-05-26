mod common;

use common::{client_for, Mock};
use serde_json::json;

#[tokio::test]
async fn verify() {
    let mock = Mock::one_shot(200, r#"{"ok":true,"score":0.95}"#);
    let c = client_for(&mock.base_url);
    c.captcha().verify(json!({"token":"abc"})).await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/captcha/verify");
    assert!(cap.idempotency_key.unwrap().starts_with("idem_"));
}

#[tokio::test]
async fn create_widget() {
    let mock = Mock::one_shot(200, r#"{"id":"w_1"}"#);
    let c = client_for(&mock.base_url);
    c.captcha().create_widget(json!({"site":"x"})).await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.path, "/v1/captcha/widgets");
}

#[tokio::test]
async fn unknown_code_is_contract_break() {
    let mock = Mock::one_shot(
        500,
        r#"{"error":{"code":"NOT_IN_REGISTRY","message":"x","module":"captcha"}}"#,
    );
    let c = client_for(&mock.base_url);
    let err = c.captcha().verify(json!({})).await.unwrap_err();
    // Unknown code variant — not a normal Api error.
    match err {
        infrai::InfraiError::UnknownCode { code } => assert_eq!(code, "NOT_IN_REGISTRY"),
        other => panic!("expected UnknownCode, got {other:?}"),
    }
}
