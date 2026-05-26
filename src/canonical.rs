//! Byte-exact canonical JSON serialization.
//!
//! This module is `#![no_std]`-friendly (it only depends on `serde_json` + `alloc`).
//! The implementation **must produce byte-identical output across all 8 SDKs**
//! (python / typescript / go / rust / java / csharp / ruby / php).
//!
//! Rules (from `infrai-spec/fixtures/canonicalize.py`):
//!
//! 1. UTF-8.
//! 2. **No insignificant whitespace** — `,` and `:` carry no surrounding space.
//! 3. Object keys sorted by codepoint (lexicographic).
//! 4. **Output always ends with a single trailing LF byte (0x0a).**
//! 5. Numbers serialized in the shortest round-trip form (delegated to `serde_json`).
//! 6. `null` fields are kept; the caller decides whether to elide them upstream.

use serde_json::Value;
use sha2::{Digest, Sha256};

/// Canonicalize an arbitrary `serde_json::Value` into a byte-exact string,
/// terminated by a single trailing LF (`\n`).
pub fn to_canonical_string(value: &Value) -> String {
    let mut out = String::new();
    write_value(value, &mut out);
    out.push('\n');
    out
}

/// Canonicalize then UTF-8-encode.
pub fn to_canonical_bytes(value: &Value) -> Vec<u8> {
    to_canonical_string(value).into_bytes()
}

/// SHA-256 of the canonical encoding. This is what the server-side
/// idempotency key derivation uses for `content_hash`.
pub fn content_hash_hex(value: &Value) -> String {
    let bytes = to_canonical_bytes(value);
    let digest = Sha256::digest(&bytes);
    let mut s = String::with_capacity(64);
    for b in digest {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

fn write_value(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => out.push_str(&n.to_string()),
        Value::String(s) => write_string(s, out),
        Value::Array(arr) => {
            out.push('[');
            for (i, item) in arr.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_value(item, out);
            }
            out.push(']');
        }
        Value::Object(map) => {
            // Sort keys by codepoint.
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for (i, k) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_string(k, out);
                out.push(':');
                write_value(&map[*k], out);
            }
            out.push('}');
        }
    }
}

fn write_string(s: &str, out: &mut String) {
    // RFC 8259 / serde_json-compatible escaping.
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Derive the canonical idempotency hash:
/// `sha256(account_id + "\x1f" + idempotency_key + "\x1f" + capability + "\x1f" + content_hash)`.
///
/// `\x1f` is the ASCII Unit Separator; chosen because it cannot appear in any
/// id-like field. Matches the Python/TS/Go SDKs byte-for-byte.
pub fn idempotency_hash(
    account_id: &str,
    idempotency_key: &str,
    capability: &str,
    content_hash: &str,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(account_id.as_bytes());
    hasher.update(b"\x1f");
    hasher.update(idempotency_key.as_bytes());
    hasher.update(b"\x1f");
    hasher.update(capability.as_bytes());
    hasher.update(b"\x1f");
    hasher.update(content_hash.as_bytes());
    let digest = hasher.finalize();
    let mut s = String::with_capacity(64);
    for b in digest {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn empty_object() {
        assert_eq!(to_canonical_string(&json!({})), "{}\n");
    }

    #[test]
    fn sorts_keys() {
        assert_eq!(
            to_canonical_string(&json!({"b": 2, "a": 1})),
            "{\"a\":1,\"b\":2}\n"
        );
    }

    #[test]
    fn nested_sort() {
        let v = json!({"z": {"y": 1, "x": 2}, "a": [3, 2, 1]});
        assert_eq!(
            to_canonical_string(&v),
            "{\"a\":[3,2,1],\"z\":{\"x\":2,\"y\":1}}\n"
        );
    }

    #[test]
    fn escapes() {
        assert_eq!(
            to_canonical_string(&json!("hi\nthere")),
            "\"hi\\nthere\"\n"
        );
    }

    #[test]
    fn trailing_newline_present() {
        let s = to_canonical_string(&json!({"a": 1}));
        assert!(s.ends_with('\n'), "missing trailing LF: {:?}", s);
        // exactly one trailing LF
        assert!(!s.ends_with("\n\n"), "double trailing LF: {:?}", s);
    }

    #[test]
    fn content_hash_stable() {
        let v = json!({"b": 2, "a": 1});
        let h1 = content_hash_hex(&v);
        let h2 = content_hash_hex(&json!({"a": 1, "b": 2}));
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 64);
    }
}
