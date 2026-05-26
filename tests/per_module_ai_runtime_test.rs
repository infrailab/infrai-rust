mod common;

use common::{client_for, Mock};

#[tokio::test]
async fn chat_send_hits_completion_path() {
    let mock = Mock::one_shot(
        200,
        r#"{"id":"chatcmpl_1","model":"gpt-4o-mini","choices":[],"usage":{}}"#,
    );
    let c = client_for(&mock.base_url);
    let _r = c
        .ai_runtime()
        .chat()
        .model("gpt-4o-mini")
        .user("hello")
        .send()
        .await
        .unwrap();
    let cap = mock.captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/ai/chat"); // canonical SSOT (was /v1/ai/chat/completions)
    assert!(cap.idempotency_key.unwrap().starts_with("idem_"));
    assert!(cap.body.contains("\"model\":\"gpt-4o-mini\""));
}

#[tokio::test]
async fn embed_hits_embeddings_path() {
    let mock = Mock::one_shot(200, r#"{"data":[]}"#);
    let c = client_for(&mock.base_url);
    c.ai_runtime()
        .embed("text-embedding-3-small", vec!["a".into(), "b".into()])
        .await
        .unwrap();
    let cap = mock.captured();
    assert_eq!(cap.path, "/v1/ai/embed"); // canonical SSOT (was /v1/ai/embeddings)
}

#[tokio::test]
async fn vendor_down_is_retryable() {
    let mock = Mock::one_shot(
        503,
        r#"{"error":{"code":"VENDOR_DOWN","message":"x","module":"ai_runtime"}}"#,
    );
    let c = client_for(&mock.base_url);
    let err = c
        .ai_runtime()
        .embed("m", vec!["a".into()])
        .await
        .unwrap_err();
    assert_eq!(err.code(), Some("VENDOR_DOWN"));
    assert!(err.is_retryable());
}
