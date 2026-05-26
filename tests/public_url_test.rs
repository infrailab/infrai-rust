//! Tests for `PublicUrlModule`.

mod common;

use common::{client_for, Mock};
use serde_json::json;

#[tokio::test]
async fn create_attaches_idempotency_and_auth() {
    let mock = Mock::one_shot(
        200,
        r#"{"url_id":"u_1","url":"https://x.infrai.app","subdomain":"x","state":"active","created_at":"2026-01-01T00:00:00Z"}"#,
    );
    let c = client_for(&mock.base_url);
    let r = c.public_url().create(json!({"ttl_seconds": 3600})).await.unwrap();
    assert_eq!(r["url_id"], "u_1");
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/public-url");
    assert!(cap.idempotency_key.unwrap().starts_with("idem_"));
    assert_eq!(cap.authorization.as_deref(), Some("Bearer sk_test"));
}

#[tokio::test]
async fn claim() {
    let mock = Mock::one_shot(200, r#"{"url_id":"u_1","state":"claimed"}"#);
    let c = client_for(&mock.base_url);
    let r = c.public_url().claim("u_1").await.unwrap();
    assert_eq!(r["state"], "claimed");
    let cap = mock.captured();
    assert_eq!(cap.path, "/v1/public-url/u_1/claim");
}

#[tokio::test]
async fn get_one() {
    let mock = Mock::one_shot(200, r#"{"url_id":"u_1","state":"active"}"#);
    let c = client_for(&mock.base_url);
    let r = c.public_url().get("u_1").await.unwrap();
    assert_eq!(r["url_id"], "u_1");
    let cap = mock.captured();
    assert_eq!(cap.method, "GET");
    assert_eq!(cap.path, "/v1/public-url/u_1");
}

#[tokio::test]
async fn revoke_is_delete() {
    let mock = Mock::one_shot(200, r#"{"ok":true}"#);
    let c = client_for(&mock.base_url);
    c.public_url().revoke("u_1").await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "DELETE");
    assert_eq!(cap.path, "/v1/public-url/u_1");
}
