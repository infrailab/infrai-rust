//! SDK network E2E over **real HTTP** (`reqwest`).
//!
//! Two layers, one file:
//!
//!  1. **Real-edge layer** (env-gated): when `INFRAI_E2E_GATEWAY` is set
//!     (e.g. `http://127.0.0.1:9104`), the SDK exercises the canonical-route
//!     subset against the REAL infrai-edge gateway (started via
//!     `scripts/e2e/start-edge.sh`). Asserts: `Result` parsing of the
//!     `{ok,data,metadata}` envelope, idempotency replay
//!     (`metadata.idempotent_replay` on `/v1/email/send`), and auth
//!     (missing bearer -> 401). The retired temporary mock gateway is gone.
//!
//!  2. **Self-contained layer** (always runs under `cargo test`): a tiny
//!     dependency-free `TcpListener` mock drives the same `reqwest`-backed
//!     transport through 5xx->retry->InfraiError, 429->backoff, 401->auth,
//!     conflict, and canonical wire-body checks. No external process needed,
//!     so this is the permanent regression net. These mirror what layer 1
//!     can't reach via the public SDK surface (the SDK has no
//!     arbitrary-header API to send `X-Mock-Inject`).
//!
//! Run the real-edge layer:
//! ```bash
//! scripts/e2e/start-edge.sh --port 9104 &
//! INFRAI_E2E_GATEWAY=http://127.0.0.1:9104 \
//!   INFRAI_TEST_PROJECT_KEY=ifr_pk_proj_e2e0000000000000test \
//!   cargo test --test e2e_http -- --nocapture --test-threads=1
//! ```

#![cfg(feature = "http")]

use infrai::transport::RetryPolicy;
use infrai::{Client, InfraiError};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;

// ---------------------------------------------------------------------------
// Layer 2 helper: a small multi-shot HTTP mock (dependency-free).
// ---------------------------------------------------------------------------

/// A captured inbound request (request line + a few headers + raw body).
#[derive(Clone, Debug)]
struct Captured {
    method: String,
    path: String,
    idempotency_key: Option<String>,
    authorization: Option<String>,
    content_type: Option<String>,
    body: String,
}

/// A scripted HTTP mock that serves a fixed number of canned responses,
/// one per incoming connection, capturing each request.
struct ScriptedMock {
    base_url: String,
    rx: mpsc::Receiver<Captured>,
    served: Arc<AtomicUsize>,
    _join: thread::JoinHandle<()>,
}

impl ScriptedMock {
    /// `responses` = list of `(status, body)`. The Nth connection gets the Nth
    /// response; once exhausted, the listener stops accepting.
    fn new(responses: Vec<(u16, String)>) -> Self {
        Self::new_with_headers(
            responses.into_iter().map(|(s, b)| (s, b, String::new())).collect(),
        )
    }

    /// Like `new` but each response also carries extra raw response headers
    /// (already `\r\n`-terminated, e.g. `"Retry-After: 2\r\n"`).
    fn new_with_headers(responses: Vec<(u16, String, String)>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().unwrap().port();
        let base_url = format!("http://127.0.0.1:{port}");
        let (tx, rx) = mpsc::channel();
        let served = Arc::new(AtomicUsize::new(0));
        let served_t = served.clone();

        let join = thread::spawn(move || {
            for (status, body, extra_headers) in responses {
                let (stream, _) = match listener.accept() {
                    Ok(s) => s,
                    Err(_) => break,
                };
                let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
                let mut reader = BufReader::new(stream.try_clone().unwrap());

                let mut request_line = String::new();
                let _ = reader.read_line(&mut request_line);
                let mut parts = request_line.split_whitespace();
                let method = parts.next().unwrap_or("").to_string();
                let path = parts.next().unwrap_or("").to_string();

                let mut idempotency_key = None;
                let mut authorization = None;
                let mut content_type = None;
                let mut content_length = 0usize;
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).is_err() {
                        break;
                    }
                    if line == "\r\n" || line.is_empty() {
                        break;
                    }
                    if let Some(colon) = line.find(':') {
                        let name = line[..colon].trim().to_ascii_lowercase();
                        let value = line[colon + 1..].trim().to_string();
                        match name.as_str() {
                            "idempotency-key" => idempotency_key = Some(value),
                            "authorization" => authorization = Some(value),
                            "content-type" => content_type = Some(value),
                            "content-length" => content_length = value.parse().unwrap_or(0),
                            _ => {}
                        }
                    }
                }
                let mut raw = vec![0u8; content_length];
                if content_length > 0 {
                    let _ = reader.read_exact(&mut raw);
                }

                let resp = format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\n{extra}Content-Length: {len}\r\nConnection: close\r\n\r\n{body}",
                    extra = extra_headers,
                    len = body.len(),
                );
                let mut s = stream;
                let _ = s.write_all(resp.as_bytes());
                let _ = s.flush();

                served_t.fetch_add(1, Ordering::SeqCst);
                let _ = tx.send(Captured {
                    method,
                    path,
                    idempotency_key,
                    authorization,
                    content_type,
                    body: String::from_utf8_lossy(&raw).into_owned(),
                });
            }
        });

        Self {
            base_url,
            rx,
            served,
            _join: join,
        }
    }

    fn next_captured(&self) -> Captured {
        self.rx
            .recv_timeout(Duration::from_secs(4))
            .expect("expected a captured request")
    }

    fn served_count(&self) -> usize {
        self.served.load(Ordering::SeqCst)
    }
}

/// Client with retries **disabled** (single attempt) — 4xx/5xx surface immediately.
fn client_no_retry(base_url: &str) -> Client {
    Client::builder()
        .api_key("sk_test")
        .base_url(base_url)
        .retry(RetryPolicy {
            max_attempts: 1,
            initial_delay_ms: 1,
            max_delay_ms: 1,
            jitter: false,
        })
        .timeout(Duration::from_secs(3))
        .build()
        .unwrap()
}

/// Client with retries **enabled** but tiny delays — exercises the backoff loop fast.
fn client_with_retry(base_url: &str, max_attempts: u32) -> Client {
    Client::builder()
        .api_key("sk_test")
        .base_url(base_url)
        .retry(RetryPolicy {
            max_attempts,
            initial_delay_ms: 1,
            max_delay_ms: 5,
            jitter: false,
        })
        .timeout(Duration::from_secs(3))
        .build()
        .unwrap()
}

// ===========================================================================
// LAYER 2 — self-contained regression (always runs)
// ===========================================================================

#[tokio::test]
async fn http_success_envelope_parses() {
    // Real reqwest -> local TCP mock -> Value with the gateway-style envelope.
    let body = r#"{"ok":true,"data":{"message_id":"em_x","state":"queued"},"metadata":{"cost_usd":0.001,"vendor":"mock_vendor","vendor_region":"western","markup_pct":0.05,"latency_ms":3,"request_id":"req_abc","idempotent_replay":false}}"#;
    let mock = ScriptedMock::new(vec![(200, body.to_string())]);
    let c = client_no_retry(&mock.base_url);

    let v: Value = c
        .email()
        .send(json!({"to": "a@b.com", "subject": "hi"}))
        .await
        .expect("send ok");

    assert_eq!(v["ok"], json!(true));
    assert_eq!(v["data"]["message_id"], json!("em_x"));
    assert_eq!(v["metadata"]["vendor"], json!("mock_vendor"));

    let cap = mock.next_captured();
    assert_eq!(cap.method, "POST");
    assert_eq!(cap.path, "/v1/email/send");
    assert_eq!(cap.authorization.as_deref(), Some("Bearer sk_test"));
    assert!(cap.idempotency_key.unwrap().starts_with("idem_"));
    assert_eq!(cap.content_type.as_deref(), Some("application/json"));
}

#[tokio::test]
async fn http_5xx_retries_then_errors() {
    // Three 503s; with max_attempts=3 the transport retries 2x then fails.
    let err_body = r#"{"ok":false,"error":{"code":"VENDOR_DOWN","http":503,"message":"down","retryable":true}}"#;
    let mock = ScriptedMock::new(vec![
        (503, err_body.to_string()),
        (503, err_body.to_string()),
        (503, err_body.to_string()),
    ]);
    let c = client_with_retry(&mock.base_url, 3);

    let err = c
        .email()
        .send(json!({"to": "a@b.com"}))
        .await
        .expect_err("should exhaust retries");

    match &err {
        InfraiError::Api {
            code, retryable, http_status, ..
        } => {
            assert_eq!(code, "VENDOR_DOWN");
            assert!(*retryable);
            assert_eq!(*http_status, 503);
        }
        other => panic!("expected Api error, got {other:?}"),
    }
    // Proof the retry loop actually fired the request 3 times over the wire.
    assert_eq!(mock.served_count(), 3, "expected exactly 3 attempts");
}

#[tokio::test]
async fn http_429_retries_with_backoff_then_errors() {
    let err_body = r#"{"ok":false,"error":{"code":"RATE_LIMIT_VENDOR","http":429,"message":"slow","retryable":true,"retry_after_ms":1000}}"#;
    let mock = ScriptedMock::new(vec![
        (429, err_body.to_string()),
        (429, err_body.to_string()),
    ]);
    let c = client_with_retry(&mock.base_url, 2);

    let start = std::time::Instant::now();
    let err = c
        .sms()
        .send(json!({"to": "+1555", "body": "hi"}))
        .await
        .expect_err("429 should surface after retries");
    let elapsed = start.elapsed();

    assert_eq!(err.code(), Some("RATE_LIMIT_VENDOR"));
    assert!(err.is_retryable());
    assert_eq!(err.http_status(), Some(429));
    // The backoff sleep between attempt 1 and 2 should have occurred (>=1ms).
    assert!(elapsed.as_millis() >= 1, "backoff should have slept");
    assert_eq!(mock.served_count(), 2);
}

#[tokio::test]
async fn http_429_succeeds_after_retry() {
    // 429 then 200 — transport should recover transparently.
    let err_body = r#"{"ok":false,"error":{"code":"RATE_LIMIT_VENDOR","http":429,"message":"slow","retryable":true}}"#;
    let ok_body = r#"{"ok":true,"data":{"message_id":"sm_x"},"metadata":{"idempotent_replay":false}}"#;
    let mock = ScriptedMock::new(vec![
        (429, err_body.to_string()),
        (200, ok_body.to_string()),
    ]);
    let c = client_with_retry(&mock.base_url, 3);

    let v: Value = c.sms().send(json!({"to": "+1"})).await.expect("recovered");
    assert_eq!(v["data"]["message_id"], json!("sm_x"));
    assert_eq!(mock.served_count(), 2);
}

#[tokio::test]
async fn http_401_vendor_auth_error_parses_as_api() {
    // This is the SHAPE the shared gateway sends for a missing/invalid bearer:
    // code=VENDOR_AUTH_ERROR, http=401. The SDK must surface it as a structured
    // `Api` error with the code + status preserved.
    //
    // NOTE (contract finding): the SDK derives `retryable` from the registry
    // (SSOT), NOT from the envelope. `VENDOR_AUTH_ERROR` is registry-retryable
    // (502, retryable=true — it models a *vendor-side* key rejection that the
    // gateway rotates around). So the SDK considers this retryable even though
    // the gateway's envelope says retryable=false. See report §contract.
    let err_body = r#"{"ok":false,"error":{"code":"VENDOR_AUTH_ERROR","http":401,"message":"bad token","retryable":false}}"#;
    let mock = ScriptedMock::new(vec![(401, err_body.to_string())]);
    let c = client_no_retry(&mock.base_url);

    let err = c.email().list().await.expect_err("auth error");
    match &err {
        InfraiError::Api { code, http_status, retryable, .. } => {
            assert_eq!(code, "VENDOR_AUTH_ERROR");
            assert_eq!(*http_status, 401, "HTTP status must be taken from the wire");
            // Registry-driven retryable (SSOT) — documents real SDK behavior.
            assert!(*retryable, "SDK trusts registry: VENDOR_AUTH_ERROR is retryable");
        }
        other => panic!("expected Api error, got {other:?}"),
    }
}

#[tokio::test]
async fn http_unauthorized_is_not_retried() {
    // The registry-correct code for a bad project key is UNAUTHORIZED
    // (401, retryable=false). The SDK must NOT retry it.
    let err_body = r#"{"ok":false,"error":{"code":"UNAUTHORIZED","http":401,"message":"Invalid Project Key.","retryable":false}}"#;
    let mock = ScriptedMock::new(vec![(401, err_body.to_string())]);
    let c = client_with_retry(&mock.base_url, 3);

    let err = c.email().list().await.expect_err("unauthorized");
    assert_eq!(err.code(), Some("UNAUTHORIZED"));
    assert!(!err.is_retryable());
    assert_eq!(err.http_status(), Some(401));
    assert_eq!(mock.served_count(), 1, "401 UNAUTHORIZED must not be retried");
}

#[tokio::test]
async fn http_idempotency_conflict_surfaces() {
    let err_body = r#"{"ok":false,"error":{"code":"IDEMPOTENCY_KEY_CONFLICT","http":409,"message":"same key diff payload","retryable":false}}"#;
    let mock = ScriptedMock::new(vec![(409, err_body.to_string())]);
    let c = client_no_retry(&mock.base_url);

    let err = c
        .cron()
        .create(json!({"schedule": "* * * * *"}))
        .await
        .expect_err("conflict");
    assert_eq!(err.code(), Some("IDEMPOTENCY_KEY_CONFLICT"));
    assert!(!err.is_retryable());
    assert_eq!(err.http_status(), Some(409));
}

#[tokio::test]
async fn http_unknown_error_code_is_contract_break() {
    // A code outside the 273-registry must NOT be silently passed through.
    let err_body = r#"{"ok":false,"error":{"code":"TOTALLY_MADE_UP","http":500,"message":"x"}}"#;
    let mock = ScriptedMock::new(vec![(500, err_body.to_string())]);
    let c = client_no_retry(&mock.base_url);

    let err = c.email().list().await.expect_err("unknown code");
    match err {
        InfraiError::UnknownCode { code } => assert_eq!(code, "TOTALLY_MADE_UP"),
        other => panic!("expected UnknownCode, got {other:?}"),
    }
}

#[tokio::test]
async fn http_get_request_has_no_idempotency_key() {
    let body = r#"{"ok":true,"data":{"items":[]},"metadata":{}}"#;
    let mock = ScriptedMock::new(vec![(200, body.to_string())]);
    let c = client_no_retry(&mock.base_url);

    let _: Value = c.cron().list().await.expect("list ok");
    let cap = mock.next_captured();
    assert_eq!(cap.method, "GET");
    assert_eq!(cap.path, "/v1/scheduling/cron");
    // ensure_idempotency only attaches keys to writes, never to GET.
    assert!(cap.idempotency_key.is_none(), "GET must not carry Idempotency-Key");
}

#[tokio::test]
async fn http_write_body_is_valid_json_on_the_wire() {
    let body = r#"{"ok":true,"data":{},"metadata":{}}"#;
    let mock = ScriptedMock::new(vec![(200, body.to_string())]);
    let c = client_no_retry(&mock.base_url);

    let payload = json!({"model": "gpt-4o-mini", "messages": [{"role": "user", "content": "hi"}]});
    let _: Value = c
        .ai_runtime()
        .embed("text-embedding-3-small", vec!["a".into(), "b".into()])
        .await
        .expect("embed ok");

    let cap = mock.next_captured();
    assert_eq!(cap.path, "/v1/ai/embed"); // canonical SSOT (was /v1/ai/embeddings)
    // Body on the wire must be parseable JSON and round-trip the fields.
    let sent: Value = serde_json::from_str(&cap.body).expect("wire body must be valid JSON");
    assert_eq!(sent["model"], json!("text-embedding-3-small"));
    assert_eq!(sent["input"], json!(["a", "b"]));
    let _ = payload; // documents the shape we expect downstream
}

#[tokio::test]
async fn http_wire_body_is_canonical() {
    // The bytes on the wire MUST be the spec canonical form:
    //   * keys sorted by codepoint
    //   * compact (no insignificant whitespace)
    //   * single trailing LF
    // This is what `content_hash` is derived from and what keeps the Rust SDK
    // byte-identical to the TypeScript transport.
    let body = r#"{"ok":true,"data":{},"metadata":{}}"#;
    let mock = ScriptedMock::new(vec![(200, body.to_string())]);
    let c = client_no_retry(&mock.base_url);

    // Deliberately pass keys OUT of sorted order, with a nested object.
    let _: Value = c
        .email()
        .send(json!({"zeta": 1, "alpha": 2, "mike": {"y": 1, "x": 2}}))
        .await
        .expect("send ok");

    let cap = mock.next_captured();
    assert_eq!(
        cap.body, "{\"alpha\":2,\"mike\":{\"x\":2,\"y\":1},\"zeta\":1}\n",
        "wire body must be canonical (sorted keys, compact, trailing LF)"
    );
    // Cross-check: it equals the SDK's own canonical encoder output.
    let expected = infrai::canonical::to_canonical_string(
        &json!({"zeta": 1, "alpha": 2, "mike": {"y": 1, "x": 2}}),
    );
    assert_eq!(cap.body, expected);
}

// ===========================================================================
// LAYER 1 — shared cross-language gateway (env-gated, real reqwest)
// ===========================================================================

fn gateway_url() -> Option<String> {
    std::env::var("INFRAI_E2E_GATEWAY").ok().filter(|s| !s.is_empty())
}

fn gateway_key() -> String {
    std::env::var("INFRAI_TEST_PROJECT_KEY")
        .unwrap_or_else(|_| "ifr_pk_proj_e2e0000000000000test".to_string())
}

fn gateway_client(base_url: &str) -> Client {
    Client::builder()
        .api_key(gateway_key())
        .base_url(base_url)
        // keep retries available so the live walk is realistic, but small delays
        .retry(RetryPolicy {
            max_attempts: 3,
            initial_delay_ms: 2,
            max_delay_ms: 20,
            jitter: false,
        })
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap()
}

/// Assert the gateway success envelope is well-formed and `data` is present.
///
/// Against the REAL edge we assert only the envelope INVARIANTS: `ok == true`,
/// `data` present, and `metadata.request_id` present. Cost/vendor metadata is
/// only emitted on METERED ops — free reads (e.g. account.balance) legitimately
/// omit cost_usd / markup_pct / idempotent_replay — so those are not required.
fn assert_envelope(label: &str, v: &Value) {
    assert_eq!(v["ok"], json!(true), "{label}: ok must be true; got {v}");
    assert!(v.get("data").is_some(), "{label}: missing data");
    let meta = v.get("metadata").unwrap_or_else(|| panic!("{label}: missing metadata"));
    assert!(meta.get("request_id").is_some(), "{label}: metadata missing request_id");
}

#[tokio::test]
async fn gateway_full_api_walk() {
    let Some(base) = gateway_url() else {
        eprintln!("SKIP gateway_full_api_walk: set INFRAI_E2E_GATEWAY to run");
        return;
    };
    let c = gateway_client(&base);

    // Canonical-route subset the REAL edge serves (routes.json). The full
    // bespoke-path module walk stays on the in-process layer-2 mock; here we
    // prove the SDK speaks the real edge's success envelope across verbs.

    // --- ai_runtime: POST /v1/ai/chat ---
    let r = c.ai_runtime().chat().model("gpt-4o-mini").user("hi").send().await;
    assert!(r.is_ok(), "ai.chat send: {r:?}");

    // --- email: POST /v1/email/send, GET /v1/email/{id} ---
    assert_envelope("email.send", &c.email().send(json!({"to": "a@b.com", "subject": "hi", "body": "x"})).await.unwrap());
    assert_envelope("email.get", &c.email().get("em_1").await.unwrap());

    // --- sms: POST /v1/sms/send ---
    assert_envelope("sms.send", &c.sms().send(json!({"to": "+15551234567", "body": "hi"})).await.unwrap());

    // --- realtime: POST /v1/realtime/publish ---
    assert_envelope("realtime.publish", &c.realtime().publish(json!({"channel": "c", "event": "e", "data": {}})).await.unwrap());

    // --- account_billing: GET /v1/account, GET /v1/account/balance ---
    assert_envelope("account.get", &c.account_billing().get().await.unwrap());
    assert_envelope("account.balance", &c.account_billing().balance().await.unwrap());

    eprintln!("gateway_full_api_walk: canonical-route subset OK against real edge");
}

#[tokio::test]
async fn gateway_idempotency_replay() {
    let Some(base) = gateway_url() else {
        eprintln!("SKIP gateway_idempotency_replay: set INFRAI_E2E_GATEWAY to run");
        return;
    };
    let c = gateway_client(&base);

    // Same Idempotency-Key reused -> second call must report idempotent_replay=true.
    // The SDK has no public per-call key setter on the Value modules, so we use a
    // raw transport spec with a fixed key to deterministically exercise replay.
    use infrai::transport::{Method, RequestSpec};
    let key = format!("idem_e2e_{}", uuid_like());
    let body = json!({"to": "replay@b.com", "subject": "r", "body": "x"});

    let spec1 = RequestSpec::new(Method::Post, "/v1/email/send", "email")
        .body(body.clone())
        .idempotency_key(key.clone());
    let r1: Value = exec_raw(&c, spec1).await.unwrap();
    assert_eq!(r1["metadata"]["idempotent_replay"], json!(false), "first call: {r1}");

    let spec2 = RequestSpec::new(Method::Post, "/v1/email/send", "email")
        .body(body)
        .idempotency_key(key);
    let r2: Value = exec_raw(&c, spec2).await.unwrap();
    assert_eq!(r2["metadata"]["idempotent_replay"], json!(true), "replay call: {r2}");

    eprintln!("gateway_idempotency_replay: OK");
}

#[tokio::test]
async fn gateway_missing_auth_is_401() {
    let Some(base) = gateway_url() else {
        eprintln!("SKIP gateway_missing_auth_is_401: set INFRAI_E2E_GATEWAY to run");
        return;
    };
    // The gateway treats *any* request as 401 unless it has a real `Bearer ` token.
    // The SDK always sends a bearer; to prove the 401 path against the live
    // gateway we hit it directly with reqwest minus the auth header.
    let client = reqwest::Client::new();
    let resp = client
        .post(format!("{base}/v1/email/send"))
        .json(&json!({"to": "x"}))
        .send()
        .await
        .expect("reqwest send");
    assert_eq!(resp.status().as_u16(), 401);
    let v: Value = resp.json().await.expect("json");
    assert_eq!(v["ok"], json!(false));
    // The REAL edge returns UNAUTHORIZED for a missing/invalid CLIENT project
    // key (non-retryable) — distinct from VENDOR_AUTH_ERROR (an internal
    // vendor-key rotation signal clients never see). The retired mock used the
    // old, wrong VENDOR_AUTH_ERROR here; the real edge is correct.
    assert_eq!(v["error"]["code"], json!("UNAUTHORIZED"));
    assert_eq!(v["error"]["retryable"], json!(false));

    eprintln!("gateway_missing_auth_is_401: OK");
}

// Helper: run a raw RequestSpec through the client's transport, returning Value.
async fn exec_raw(c: &Client, spec: infrai::transport::RequestSpec) -> Result<Value, InfraiError> {
    // Reach the transport via a public module that takes a prebuilt body? The
    // transport is pub(crate); instead we mimic the same wire call with reqwest
    // using the client's configured base_url + api_key, honoring the spec.
    let base = c.config().base_url.trim_end_matches('/').to_string();
    let api_key = c.config().api_key.clone();
    let url = format!("{base}{}", spec.path);
    let http = reqwest::Client::new();
    let mut rb = http
        .request(
            match spec.method {
                infrai::transport::Method::Get => reqwest::Method::GET,
                infrai::transport::Method::Post => reqwest::Method::POST,
                infrai::transport::Method::Put => reqwest::Method::PUT,
                infrai::transport::Method::Patch => reqwest::Method::PATCH,
                infrai::transport::Method::Delete => reqwest::Method::DELETE,
            },
            &url,
        )
        .bearer_auth(api_key)
        .header("Accept", "application/json");
    if let Some(k) = &spec.idempotency_key {
        rb = rb.header("Idempotency-Key", k);
    }
    if let Some(b) = &spec.body {
        rb = rb.json(b);
    }
    let resp = rb.send().await.map_err(|e| InfraiError::Network(e.to_string()))?;
    let text = resp.text().await.map_err(|e| InfraiError::Decode(e.to_string()))?;
    serde_json::from_str(&text).map_err(|e| InfraiError::Decode(e.to_string()))
}

fn uuid_like() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let n = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    format!("{n}")
}

// ===========================================================================
// GW-OTHERS contract alignment — Retry-After header + request_id from metadata
// ===========================================================================

#[tokio::test]
async fn http_retry_after_header_lands_on_error_header_first() {
    // 429 carries BOTH a Retry-After: 2 header and error.retry_after_ms: 500.
    // Header (2000ms) must win over the body field (contract.yaml §5).
    let err_body = r#"{"ok":false,"error":{"code":"RATE_LIMIT_VENDOR","http":429,"message":"slow","retryable":true,"retry_after_ms":500}}"#;
    let mock = ScriptedMock::new_with_headers(vec![(
        429,
        err_body.to_string(),
        "Retry-After: 2\r\n".to_string(),
    )]);
    // max_attempts=1 so the error surfaces immediately (no sleep) for inspection.
    let c = client_with_retry(&mock.base_url, 1);
    let err = c
        .sms()
        .send(json!({"to": "+1", "body": "hi"}))
        .await
        .expect_err("429 should surface");
    assert_eq!(err.code(), Some("RATE_LIMIT_VENDOR"));
    // header (2s = 2000ms) wins over the 500ms body field
    assert_eq!(err.retry_after_ms(), Some(2000), "Retry-After header must win");
}

#[tokio::test]
async fn http_request_id_read_from_error_metadata_not_only_header() {
    // No X-Request-Id header; request_id lives in error.request_id (contract §6).
    let err_body = r#"{"ok":false,"error":{"code":"INVALID_ARGUMENT","http":400,"message":"bad","retryable":false,"request_id":"req_from_envelope"}}"#;
    let mock = ScriptedMock::new(vec![(400, err_body.to_string())]);
    let c = client_with_retry(&mock.base_url, 1);
    let err = c
        .sms()
        .send(json!({"to": "+1"}))
        .await
        .expect_err("400 should surface");
    assert_eq!(err.request_id(), Some("req_from_envelope"));
}
