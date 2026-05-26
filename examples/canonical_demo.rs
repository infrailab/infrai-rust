//! Example: canonical JSON + content hash + idempotency hash, no network.

use serde_json::json;

fn main() {
    let v = json!({"b": 2, "a": [3, 1, 2], "z": {"k": null}});
    let canonical = infrai::canonical::to_canonical_string(&v);
    let content_hash = infrai::canonical::content_hash_hex(&v);
    let idem = infrai::canonical::idempotency_hash("acc_1", "k_demo", "email.send", &content_hash);
    println!("canonical    = {canonical}");
    println!("content_hash = {content_hash}");
    println!("idem_hash    = {idem}");
}
