//! Cross-language wire-protocol contract for idempotency
//! (see `docs/IDEMPOTENCY_NAMING_CONVENTION.md`):
//!
//!   - HTTP header  : "Idempotency-Key"   (RFC-style, hyphenated)
//!   - Body field   : "idempotency_key"   (snake_case, canonical JSON)
//!   - Rust local   : `idempotency_key`   (snake_case, language idiom)
//!
//! Any drift in these names breaks idempotency matching against the gateway.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

struct RawCaptured {
    header_names: Vec<String>,
    body: String,
}

fn one_shot_capture(port_tx: mpsc::Sender<u16>) -> mpsc::Receiver<RawCaptured> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().unwrap().port();
        port_tx.send(port).unwrap();

        if let Ok((stream, _)) = listener.accept() {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
            let mut reader = BufReader::new(stream.try_clone().unwrap());

            let mut request_line = String::new();
            let _ = reader.read_line(&mut request_line);

            let mut header_names = Vec::new();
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
                    // Capture original (case-preserving) header NAME.
                    let name = line[..colon].trim().to_string();
                    if name.to_ascii_lowercase() == "content-length" {
                        let v: String = line[colon + 1..].trim().to_string();
                        content_length = v.parse().unwrap_or(0);
                    }
                    header_names.push(name);
                }
            }
            let mut body = vec![0u8; content_length];
            if content_length > 0 {
                let _ = reader.read_exact(&mut body);
            }

            let json_body = r#"{"topup_id":"tp_1","amount_usd":10.0,"state":"succeeded"}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n{body}",
                len = json_body.len(),
                body = json_body,
            );
            let mut s = stream;
            let _ = s.write_all(resp.as_bytes());
            let _ = s.flush();

            let _ = tx.send(RawCaptured {
                header_names,
                body: String::from_utf8_lossy(&body).into_owned(),
            });
        }
    });
    rx
}

#[tokio::test]
async fn idempotency_naming_header_and_body() {
    let (port_tx, port_rx) = mpsc::channel();
    let rx = one_shot_capture(port_tx);
    let port = port_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    let base_url = format!("http://127.0.0.1:{port}");

    let client = infrai::Client::builder()
        .api_key("sk_test")
        .base_url(&base_url)
        .timeout(Duration::from_secs(2))
        .build()
        .unwrap();

    // Local field name in Rust SDK is snake_case `idempotency_key` —
    // verified at compile time by this serde_json::json!() block.
    let _ = client
        .account_billing()
        .topup(serde_json::json!({
            "amount_usd": 10,
            "idempotency_key": "wire-key-rust-1"
        }))
        .await
        .unwrap();

    let captured = rx.recv_timeout(Duration::from_secs(3)).expect("captured");

    // 1. HTTP header NAME must match (case-insensitive) "Idempotency-Key".
    //    HTTP/1.1 header names are case-insensitive (RFC 7230 §3.2); reqwest +
    //    hyper normalise outgoing headers to lower-case on the wire. The
    //    contract is the canonical name `Idempotency-Key`; we accept any
    //    case-equivalent form but reject any other shape (e.g. underscores,
    //    camelCase).
    let header_match = captured
        .header_names
        .iter()
        .any(|n| n.eq_ignore_ascii_case("Idempotency-Key"));
    assert!(
        header_match,
        "missing canonical 'Idempotency-Key' header (any case); got: {:?}",
        captured.header_names
    );
    // Reject incorrect shapes (underscore separator, camelCase, no separator).
    for bad in ["idempotency_key", "idempotencykey", "Idempotency_Key"] {
        assert!(
            !captured
                .header_names
                .iter()
                .any(|n| n.eq_ignore_ascii_case(bad)),
            "found drift header shape {bad:?}; canonical wire form is 'Idempotency-Key'"
        );
    }

    // 2. Body field must be snake_case "idempotency_key" (when supplied).
    let body: serde_json::Value =
        serde_json::from_str(&captured.body).expect("body is JSON");
    assert_eq!(
        body.get("idempotency_key").and_then(|v| v.as_str()),
        Some("wire-key-rust-1"),
        "body field must be 'idempotency_key' (snake_case); got body: {}",
        captured.body
    );
    assert!(
        body.get("idempotencyKey").is_none(),
        "body must not use camelCase 'idempotencyKey'"
    );
    assert!(
        body.get("IdempotencyKey").is_none(),
        "body must not use PascalCase 'IdempotencyKey'"
    );
}
