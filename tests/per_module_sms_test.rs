mod common;

use common::{client_for, Mock};
use serde_json::json;

#[tokio::test]
async fn send_attaches_idempotency() {
    let mock = Mock::one_shot(200, r#"{"id":"sms_1","state":"queued"}"#);
    let c = client_for(&mock.base_url);
    let r = c.sms().send(json!({"to":"+15550000","text":"hi"})).await.unwrap();
    assert_eq!(r["id"], "sms_1");
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/sms/send");
    assert!(cap.idempotency_key.unwrap().starts_with("idem_"));
}

#[tokio::test]
async fn get_is_plain_get() {
    let mock = Mock::one_shot(200, r#"{"id":"sms_1","state":"delivered"}"#);
    let c = client_for(&mock.base_url);
    c.sms().get("sms_1").await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "GET");
    assert_eq!(cap.path, "/v1/sms/sms_1");
    assert!(cap.idempotency_key.is_none());
}

#[tokio::test]
async fn list() {
    let mock = Mock::one_shot(200, r#"{"items":[]}"#);
    let c = client_for(&mock.base_url);
    c.sms().list().await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.path, "/v1/sms");
}

#[tokio::test]
async fn registered_error_code_maps() {
    let mock = Mock::one_shot(
        401,
        r#"{"error":{"code":"UNAUTHORIZED","message":"bad key","module":"sms"}}"#,
    );
    let c = client_for(&mock.base_url);
    let err = c.sms().get("x").await.unwrap_err();
    assert_eq!(err.code(), Some("UNAUTHORIZED"));
    assert_eq!(err.http_status(), Some(401));
}
