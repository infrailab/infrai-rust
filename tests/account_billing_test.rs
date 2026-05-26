//! Tests for `AccountBillingModule` — uses a tiny single-shot in-test HTTP
//! mock to verify path, method, idempotency key, and error mapping.

mod common;

use common::{client_for, Mock};
use serde_json::json;

#[tokio::test]
async fn balance_is_get_no_idempotency() {
    let mock = Mock::one_shot(200, r#"{"balance_usd":42.0,"currency":"USD"}"#);
    let c = client_for(&mock.base_url);
    let r = c.account_billing().balance().await.unwrap();
    assert_eq!(r["balance_usd"], 42.0);
    let cap = mock.captured();
    assert_eq!(cap.method, "GET");
    assert_eq!(cap.path, "/v1/account/balance");
    assert!(cap.idempotency_key.is_none(), "GET must NOT send Idempotency-Key");
    assert_eq!(cap.authorization.as_deref(), Some("Bearer sk_test"));
}

#[tokio::test]
async fn topup_attaches_idempotency_key() {
    let mock = Mock::one_shot(200, r#"{"topup_id":"tp_1","state":"succeeded"}"#);
    let c = client_for(&mock.base_url);
    let r = c.account_billing().topup(json!({"amount_usd": 10})).await.unwrap();
    assert_eq!(r["topup_id"], "tp_1");
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/account/topup");
    let k = cap.idempotency_key.expect("topup must have idempotency key");
    assert!(k.starts_with("idem_"), "got {k}");
    assert!(cap.body.contains("\"amount_usd\""));
}

#[tokio::test]
async fn tier_upgrade_builds_body() {
    let mock = Mock::one_shot(200, r#"{"tier":"pro"}"#);
    let c = client_for(&mock.base_url);
    let r = c.account_billing().tier_upgrade("pro").await.unwrap();
    assert_eq!(r["tier"], "pro");
    let cap = mock.captured();
    assert_eq!(cap.path, "/v1/account/tier/upgrade");
    assert!(cap.body.contains("\"target_tier\":\"pro\""));
}

#[tokio::test]
async fn error_envelope_maps_to_api_error() {
    let mock = Mock::one_shot(
        429,
        r#"{"error":{"code":"RATE_LIMIT_USER","message":"too fast","module":"account-billing"}}"#,
    );
    let c = client_for(&mock.base_url);
    let err = c
        .account_billing()
        .topup(json!({"amount_usd": 1}))
        .await
        .unwrap_err();
    assert_eq!(err.code(), Some("RATE_LIMIT_USER"));
    assert_eq!(err.http_status(), Some(429));
}
