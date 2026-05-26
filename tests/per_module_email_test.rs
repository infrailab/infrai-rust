mod common;

use common::{client_for, Mock};
use serde_json::json;

#[tokio::test]
async fn send() {
    let mock = Mock::one_shot(200, r#"{"id":"em_1"}"#);
    let c = client_for(&mock.base_url);
    c.email().send(json!({"to":"a@b","subject":"hi"})).await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/email/send");
    assert!(cap.idempotency_key.unwrap().starts_with("idem_"));
}

#[tokio::test]
async fn get() {
    let mock = Mock::one_shot(200, r#"{"id":"em_1"}"#);
    let c = client_for(&mock.base_url);
    c.email().get("em_1").await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.path, "/v1/email/em_1");
}

#[tokio::test]
async fn verify_domain() {
    let mock = Mock::one_shot(200, r#"{"ok":true}"#);
    let c = client_for(&mock.base_url);
    c.email().verify_domain(json!({"domain":"x.com"})).await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.path, "/v1/email/domains/verify");
}

#[tokio::test]
async fn rate_limited_error() {
    let mock = Mock::one_shot(
        429,
        r#"{"error":{"code":"RATE_LIMIT_USER","message":"slow","module":"email"}}"#,
    );
    let c = client_for(&mock.base_url);
    let err = c.email().list().await.unwrap_err();
    assert_eq!(err.code(), Some("RATE_LIMIT_USER"));
}
