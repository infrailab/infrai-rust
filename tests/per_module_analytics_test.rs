mod common;

use common::{client_for, Mock};
use serde_json::json;

#[tokio::test]
async fn track() {
    let mock = Mock::one_shot(200, r#"{"ok":true}"#);
    let c = client_for(&mock.base_url);
    c.analytics().track(json!({"event":"click"})).await.unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/analytics/track");
    assert!(cap.idempotency_key.unwrap().starts_with("idem_"));
}
