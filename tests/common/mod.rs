//! Tiny in-test HTTP mock — no extra deps.
//!
//! Spawns a `std::net::TcpListener` in a background thread that:
//!  1. Parses the request line + headers,
//!  2. Captures method / path / `Idempotency-Key` / `Authorization`,
//!  3. Sends back a fixed status + JSON body,
//!  4. Returns the captured `Captured` once the request has been read.
//!
//! Designed for a **single request** per server instance — restart for each
//! test case (cheap).

#![allow(dead_code)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub struct Captured {
    pub method: String,
    pub path: String,
    pub idempotency_key: Option<String>,
    pub authorization: Option<String>,
    pub body: String,
}

pub struct Mock {
    pub base_url: String,
    rx: mpsc::Receiver<Captured>,
    _join: thread::JoinHandle<()>,
}

impl Mock {
    /// Start a one-shot mock that responds to **one** incoming request with
    /// `status` + `json_body` and captures what came in.
    pub fn one_shot(status: u16, json_body: &'static str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().unwrap().port();
        let base_url = format!("http://127.0.0.1:{port}");
        let (tx, rx) = mpsc::channel();

        let join = thread::spawn(move || {
            // Only accept one connection.
            if let Ok((stream, _)) = listener.accept() {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
                let mut reader = BufReader::new(stream.try_clone().unwrap());

                // Request line.
                let mut request_line = String::new();
                let _ = reader.read_line(&mut request_line);
                let mut parts = request_line.split_whitespace();
                let method = parts.next().unwrap_or("").to_string();
                let path = parts.next().unwrap_or("").to_string();

                // Headers.
                let mut idempotency_key = None;
                let mut authorization = None;
                let mut content_length = 0usize;
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).is_err() { break; }
                    if line == "\r\n" || line.is_empty() { break; }
                    let lower = line.to_ascii_lowercase();
                    // Header values are case-sensitive (we want "Bearer sk_test"
                    // not "bearer sk_test"), so we match on the lowercase NAME
                    // but capture the original VALUE.
                    if let Some(colon) = line.find(':') {
                        let name = lower[..colon].trim().to_string();
                        let value = line[colon + 1..].trim().to_string();
                        match name.as_str() {
                            "idempotency-key" => idempotency_key = Some(value),
                            "authorization"   => authorization = Some(value),
                            "content-length"  => content_length = value.parse().unwrap_or(0),
                            _ => {}
                        }
                    }
                }
                let mut body = vec![0u8; content_length];
                if content_length > 0 {
                    let _ = reader.read_exact(&mut body);
                }

                let resp = format!(
                    "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n{body}",
                    status = status,
                    len = json_body.len(),
                    body = json_body,
                );
                let mut s = stream;
                let _ = s.write_all(resp.as_bytes());
                let _ = s.flush();

                let _ = tx.send(Captured {
                    method,
                    path,
                    idempotency_key,
                    authorization,
                    body: String::from_utf8_lossy(&body).into_owned(),
                });
            }
        });

        Self { base_url, rx, _join: join }
    }

    /// Block until the one-shot server has processed its request.
    pub fn captured(self) -> Captured {
        self.rx.recv_timeout(Duration::from_secs(3)).expect("captured request")
    }
}

/// Build a client pointed at the mock with retries disabled so 4xx/5xx
/// surface immediately.
pub fn client_for(base_url: &str) -> infrai::Client {
    use infrai::transport::RetryPolicy;
    infrai::Client::builder()
        .api_key("sk_test")
        .base_url(base_url)
        .retry(RetryPolicy {
            max_attempts: 1,
            initial_delay_ms: 1,
            max_delay_ms: 1,
            jitter: false,
        })
        .timeout(Duration::from_secs(2))
        .build()
        .unwrap()
}
