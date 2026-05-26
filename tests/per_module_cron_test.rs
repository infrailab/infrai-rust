mod common;

use common::{client_for, Mock};
use serde_json::json;

#[tokio::test]
async fn create() {
    let mock = Mock::one_shot(200, r#"{"id":"cr_1"}"#);
    let c = client_for(&mock.base_url);
    c.cron().create(json!({"name":"x","schedule":"* * * * *"})).await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/scheduling/cron");
    assert!(cap.idempotency_key.unwrap().starts_with("idem_"));
}

#[tokio::test]
async fn list() {
    let mock = Mock::one_shot(200, r#"{"jobs":[]}"#);
    let c = client_for(&mock.base_url);
    c.cron().list().await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "GET");
    assert_eq!(cap.path, "/v1/scheduling/cron");
}

#[tokio::test]
async fn delete() {
    let mock = Mock::one_shot(200, r#"{"ok":true}"#);
    let c = client_for(&mock.base_url);
    c.cron().delete("cr_1").await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "DELETE");
    assert_eq!(cap.path, "/v1/scheduling/cron/cr_1");
}
