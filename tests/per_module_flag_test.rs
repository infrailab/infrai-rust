mod common;

use common::{client_for, Mock};
use serde_json::json;

#[tokio::test]
async fn create() {
    let mock = Mock::one_shot(200, r#"{"key":"f1"}"#);
    let c = client_for(&mock.base_url);
    c.flag().create(json!({"key":"f1"})).await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/observability/flags");
}

#[tokio::test]
async fn is_enabled() {
    let mock = Mock::one_shot(200, r#"{"enabled":true}"#);
    let c = client_for(&mock.base_url);
    c.flag().is_enabled("f1").await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "GET");
    assert_eq!(cap.path, "/v1/observability/flags/f1");
}
