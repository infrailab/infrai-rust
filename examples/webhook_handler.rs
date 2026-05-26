//! Example: verify a webhook signature using only `infrai::canonical`.
//!
//! Webhook verification is intentionally network-free so it can run inside any
//! framework (axum, actix-web, hyper, lambda, etc.). The verification rule:
//!
//! ```text
//! sig = sha256(secret + "\x1f" + timestamp + "\x1f" + canonical(body))
//! ```

use sha2::{Digest, Sha256};

fn verify(secret: &str, timestamp: &str, body: &serde_json::Value, expected: &str) -> bool {
    let canonical = infrai::canonical::to_canonical_bytes(body);
    let mut h = Sha256::new();
    h.update(secret.as_bytes());
    h.update(b"\x1f");
    h.update(timestamp.as_bytes());
    h.update(b"\x1f");
    h.update(&canonical);
    let digest = h.finalize();
    let mut hex = String::new();
    for b in digest {
        hex.push_str(&format!("{:02x}", b));
    }
    hex == expected
}

fn main() {
    let body = serde_json::json!({"event":"email.delivered","id":"em_1"});
    let secret = "whsec_demo";
    let ts = "1700000000";

    // Compute the matching signature, then verify it.
    let mut h = Sha256::new();
    h.update(secret.as_bytes());
    h.update(b"\x1f");
    h.update(ts.as_bytes());
    h.update(b"\x1f");
    h.update(&infrai::canonical::to_canonical_bytes(&body));
    let mut sig = String::new();
    for b in h.finalize() {
        sig.push_str(&format!("{:02x}", b));
    }
    assert!(verify(secret, ts, &body, &sig));
    println!("webhook verified, sig = {sig}");
}
